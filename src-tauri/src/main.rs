#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agents;
mod favorites;
mod hook;
mod local_model;
mod question;
mod settings;
mod speech;
mod translate;

use agents::Computer;
use favorites::{Favorite, Word};
use local_model::{LocalModel, voice_model};
use question::Question;
use serde_json::{Map, Value, json};
use settings::Settings;
use std::collections::{BTreeSet, VecDeque};
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tauri::async_runtime::{JoinHandle, spawn};
use tauri::ipc::Response;
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};
use translate::{Endpoint, Failure, look_up, on_this_computer, speak, translate};

const WINDOW_WIDTH: f64 = 540.0;

struct App {
    settings: Mutex<Settings>,
    http: reqwest::Client,
    model: tokio::sync::Mutex<Option<LocalModel>>,
    speaker: tokio::sync::Mutex<Option<LocalModel>>,
    job: Mutex<Option<JoinHandle<()>>>,
    seen: Mutex<VecDeque<String>>,
    /// The agents that have asked something since the app started.
    heard: Mutex<BTreeSet<&'static str>>,
    /// Where the visible shape is inside the window: left, top, right, bottom.
    shape: Mutex<[f64; 4]>,
    /// A broken setup is shown once, not after every question.
    complained: AtomicBool,
}

impl App {
    fn settings(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    async fn endpoint(&self) -> Result<Endpoint, Failure> {
        let settings = self.settings();
        if settings.engine == "api" {
            return service(settings.api_url, settings.api_model, settings.api_extra, None);
        }
        let mut endpoint = self.local(&self.model, &settings.model_path).await?;
        endpoint.extra =
            json!({"temperature": 0.2, "max_tokens": 300, "chat_template_kwargs": {"enable_thinking": false}})
                .as_object()
                .cloned()
                .unwrap();
        Ok(endpoint)
    }

    async fn speech_endpoint(&self) -> Result<Endpoint, Failure> {
        let settings = self.settings();
        if settings.voice_engine == "api" {
            return service(settings.speech_url, settings.speech_model, Map::new(), None);
        }
        let (model, _) = voice_model(&settings.target).ok_or(Failure::ModelMissing)?;
        self.local(&self.speaker, &model).await
    }

    async fn local(&self, slot: &tokio::sync::Mutex<Option<LocalModel>>, file: &Path) -> Result<Endpoint, Failure> {
        let mut model = slot.lock().await;
        if !model.as_mut().is_some_and(|model| model.runs(file)) {
            *model = None;
            *model = Some(LocalModel::start(file, &self.http).await?);
        }
        Ok(model.as_ref().unwrap().endpoint())
    }

    /// Keeps a model loaded only while it is going to be used.
    async fn refresh_model(&self) -> Result<(), Failure> {
        let settings = self.settings();
        if wants_speaker(&settings) {
            let _ = self.speech_endpoint().await; // without it the system voice reads
        } else {
            *self.speaker.lock().await = None;
        }
        if settings.engine == "local" && !settings.paused {
            return self.endpoint().await.map(drop);
        }
        *self.model.lock().await = None;
        Ok(())
    }

    fn cancel_job(&self) {
        if let Some(job) = self.job.lock().unwrap().take() {
            job.abort();
        }
    }
}

/// A borrowed voice is used only when the user picked one, by its name such as "Seoyeon_ko_F_1".
fn wants_speaker(settings: &Settings) -> bool {
    let picked = settings.local_voice.contains("_F_") || settings.local_voice.contains("_M_");
    let ready = voice_model(&settings.target).is_some_and(|(_, native)| native || picked);
    settings.voice_engine == "local" && settings.sound && !settings.paused && ready
}

/// An online service, with the key given or else the one saved for that address.
fn service(url: String, model: String, extra: Map<String, Value>, key: Option<String>) -> Result<Endpoint, Failure> {
    let key = key.or_else(|| settings::api_key(&url)).unwrap_or_default();
    // Servers on this computer, such as LM Studio and Ollama, work without a key.
    if url.trim().is_empty() || model.trim().is_empty() || (key.is_empty() && !on_this_computer(&url)) {
        return Err(Failure::ApiIncomplete);
    }
    Ok(Endpoint { url: url.trim().into(), key, model: model.trim().into(), extra })
}

fn on_event(app: &AppHandle, event: Vec<u8>) {
    let state = app.state::<App>();
    let settings = state.settings();
    if settings.paused {
        return;
    }
    let Some(question) = Question::from_hook(&event) else { return };
    if state.heard.lock().unwrap().insert(question.agent) {
        let _ = app.emit("agents", ());
    }
    let Some(text) = question::clean(&question.prompt, &settings.native) else { return };
    if let Some(id) = question.id {
        let mut seen = state.seen.lock().unwrap();
        if seen.contains(&id) {
            return;
        }
        seen.push_back(id);
        if seen.len() > 200 {
            seen.pop_front();
        }
    }
    // Only the newest question matters. An older one still being translated is dropped.
    state.cancel_job();
    let handle = app.clone();
    let job = spawn(async move { answer(&handle, &settings, &text).await });
    *state.job.lock().unwrap() = Some(job);
}

async fn answer(app: &AppHandle, settings: &Settings, text: &str) {
    let state = app.state::<App>();
    let started = Instant::now();
    let _ = app.emit("thinking", ());
    let result = match state.endpoint().await {
        Ok(endpoint) => translate(&state.http, &endpoint, settings, text).await,
        Err(failure) => Err(failure),
    };
    match result {
        Ok(lines) => {
            state.complained.store(false, Ordering::Relaxed);
            eprintln!("sentences ready after {} ms", started.elapsed().as_millis());
            let _ = app.emit("card", json!({"source": text, "lines": lines, "lang": settings.target}));
        }
        Err(failure) => {
            eprintln!("no sentences: {failure:?}");
            complain(app, failure);
        }
    }
}

fn complain(app: &AppHandle, failure: Failure) {
    let again = app.state::<App>().complained.swap(true, Ordering::Relaxed);
    let quiet = again || failure == Failure::BadAnswer;
    let _ = if quiet { app.emit("nothing", ()) } else { app.emit("problem", failure) };
}

async fn refresh_model(app: &AppHandle) {
    let state = app.state::<App>();
    state.complained.store(false, Ordering::Relaxed);
    if let Err(failure) = state.refresh_model().await {
        complain(app, failure);
    }
}

#[tauri::command]
fn get_settings(state: State<App>) -> Value {
    let mut settings = json!(state.settings());
    // true for a native voice, false for borrowed ones, null for none
    settings["native_voice"] = voice_model(&state.settings().target).map(|(_, native)| native).into();
    settings
}

/// Starts the speech model if needed and says which voices it has.
#[tauri::command]
async fn local_voices(state: State<'_, App>) -> Result<Vec<String>, Failure> {
    let (file, _) = voice_model(&state.settings().target).ok_or(Failure::ModelMissing)?;
    state.local(&state.speaker, &file).await?;
    let speaker = state.speaker.lock().await;
    let voices = speaker.as_ref().ok_or(Failure::ModelFailed)?.voices(&state.http).await;
    voices.ok_or(Failure::ModelFailed)
}

#[tauri::command]
fn has_key(url: String) -> bool {
    settings::api_key(&url).is_some()
}

fn merge(before: &Settings, patch: serde_json::Map<String, Value>) -> serde_json::Result<Settings> {
    let mut merged = json!(before);
    for (name, value) in patch {
        // "api" is switched on by `use_api` and `use_speech_api` alone, once the service has answered.
        if !matches!(name.as_str(), "engine" | "voice_engine") || value != "api" {
            merged[name] = value;
        }
    }
    let mut after: Settings = serde_json::from_value(merged)?;
    if after.target != before.target {
        after.local_voice.clear(); // a voice picked for Spanish would read Japanese too
    }
    Ok(after)
}

#[tauri::command]
fn change_settings(app: AppHandle, state: State<App>, patch: serde_json::Map<String, Value>) -> Result<(), String> {
    let before = state.settings();
    let after = merge(&before, patch).map_err(|error| error.to_string())?;
    after.save().map_err(|error| error.to_string())?;
    if after.paused {
        state.cancel_job();
    }
    let models = |s: &Settings| (s.paused, s.engine.clone(), wants_speaker(s), s.target.clone());
    let model_changed = models(&after) != models(&before);
    *state.settings.lock().unwrap() = after;
    if model_changed {
        spawn(async move { refresh_model(&app).await });
    }
    Ok(())
}

/// Tries the service with one sentence and switches to it only when that works.
#[tauri::command]
async fn use_api(
    app: AppHandle,
    url: String,
    model: String,
    key: String,
    extra: Map<String, Value>,
) -> Result<(), Failure> {
    let state = app.state::<App>();
    let new_key = Some(key).filter(|key| !key.is_empty());
    let mut endpoint = service(url, model, extra, new_key.clone())?;
    let sample = Settings { native: "zh".into(), ..state.settings() };
    let text = "这个按钮点了没反应，帮我看看";
    let mut result = translate(&state.http, &endpoint, &sample, text).await;
    if result == Err(Failure::Refused) && !endpoint.extra.is_empty() {
        endpoint.extra.clear(); // the service may not know these settings any more
        result = translate(&state.http, &endpoint, &sample, text).await;
    }
    result?;
    if let Some(key) = new_key {
        settings::save_api_key(&endpoint.url, &key).map_err(|_| Failure::KeyNotSaved)?;
    }
    {
        let mut settings = state.settings.lock().unwrap();
        settings.engine = "api".into();
        settings.api_url = endpoint.url;
        settings.api_model = endpoint.model;
        settings.api_extra = endpoint.extra;
        let _ = settings.save();
    }
    refresh_model(&app).await;
    Ok(())
}

/// The same for a speech service. Returns the test sentence as sound.
#[tauri::command]
async fn use_speech_api(
    app: AppHandle,
    url: String,
    model: String,
    key: String,
    voice: String,
    text: String,
) -> Result<Response, Failure> {
    let state = app.state::<App>();
    let new_key = Some(key).filter(|key| !key.is_empty());
    let endpoint = service(url, model, Map::new(), new_key.clone())?;
    let sample = Settings { voice_engine: "api".into(), ..state.settings() };
    let sound = speak(&state.http, &endpoint, &sample, voice.trim(), &text).await?;
    if let Some(key) = new_key {
        settings::save_api_key(&endpoint.url, &key).map_err(|_| Failure::KeyNotSaved)?;
    }
    {
        let mut settings = state.settings.lock().unwrap();
        settings.voice_engine = "api".into();
        if let Some(region) = speech::azure_region(&endpoint.url) {
            settings.speech_region = region;
        }
        settings.speech_url = endpoint.url;
        settings.speech_model = endpoint.model;
        settings.speech_voice = voice.trim().into();
        let _ = settings.save();
    }
    refresh_model(&app).await;
    Ok(Response::new(sound))
}

#[tauri::command]
async fn read_aloud(state: State<'_, App>, text: String, voice: String) -> Result<Response, Failure> {
    let endpoint = state.speech_endpoint().await?;
    speak(&state.http, &endpoint, &state.settings(), &voice, &text).await.map(Response::new)
}

#[tauri::command]
async fn pick_model(app: AppHandle) -> bool {
    let state = app.state::<App>();
    let current = state.settings().model_path;
    let (send, picked) = tokio::sync::oneshot::channel();
    // rfd's async picker hangs on our narrow window, which cuts it off. This one stands on its own.
    let _ = app.run_on_main_thread(move || {
        let mut picker = rfd::FileDialog::new().add_filter("GGUF", &["gguf"]);
        if let Some(folder) = current.parent().filter(|folder| folder.is_dir()) {
            picker = picker.set_directory(folder);
        }
        let _ = send.send(picker.pick_file());
    });
    let Ok(Some(path)) = picked.await else { return false };
    {
        let mut settings = state.settings.lock().unwrap();
        settings.engine = "local".into();
        settings.model_path = path;
        let _ = settings.save();
    }
    refresh_model(&app).await;
    true
}

#[tauri::command]
async fn get_agents(state: State<'_, App>) -> Result<Vec<agents::Found>, ()> {
    let heard = state.heard.lock().unwrap().clone();
    Ok(Computer::this().agents(&heard))
}

#[tauri::command]
async fn connect_agent(id: String) -> Result<(), Failure> {
    let connected = tauri::async_runtime::spawn_blocking(move || Computer::this().connect(&id)).await;
    connected.unwrap_or(Err(Failure::AgentFailed))
}

/// Opens the page to ask for an agent, or the list of those that work.
#[tauri::command]
fn open_agent_page(id: Option<String>) {
    let page = agents::page(id.as_deref());
    #[cfg(windows)]
    let opened = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", &page]).spawn();
    #[cfg(not(windows))]
    let opened = std::process::Command::new("open").arg(&page).spawn();
    if let Err(error) = opened {
        eprintln!("cannot open the browser: {error}");
    }
}

#[tauri::command]
async fn explain_word(
    state: State<'_, App>,
    place: [String; 3],
    lang: String,
    question: String,
) -> Result<(Word, String), Failure> {
    let endpoint = state.endpoint().await?;
    // A saved word may be in a language learned before.
    let settings = Settings { target: lang, ..state.settings() };
    look_up(&state.http, &endpoint, &settings, &place, &question).await
}

#[tauri::command]
fn get_favorites() -> Result<Vec<Favorite>, String> {
    favorites::load().map_err(|error| error.to_string())
}

#[tauri::command]
fn save_favorites(list: Vec<Favorite>) -> Result<(), String> {
    favorites::save(&list).map_err(|error| error.to_string())
}

#[tauri::command]
fn set_shape(state: State<App>, shape: [f64; 4]) {
    *state.shape.lock().unwrap() = shape;
}

/// The window takes the keyboard only while there is something to type into.
#[tauri::command]
fn accept_typing(window: WebviewWindow, on: bool) {
    let _ = window.set_focusable(on);
    if on {
        let _ = window.set_focus();
    }
}

/// The page is listening, so a model that cannot start can be reported now.
#[tauri::command]
async fn ready(app: AppHandle) {
    refresh_model(&app).await;
}

#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

/// A full-height strip on the right edge. Everything outside the visible shape lets clicks through.
fn place(window: &WebviewWindow) -> Option<()> {
    let monitor = window.primary_monitor().ok()??;
    let (area, scale) = (monitor.work_area(), monitor.scale_factor());
    let width = (WINDOW_WIDTH * scale) as u32;
    let left = area.position.x + area.size.width as i32 - width as i32;
    let (position, size) =
        (tauri::PhysicalPosition::new(left, area.position.y), tauri::PhysicalSize::new(width, area.size.height));
    if window.outer_position().ok()? != position || window.inner_size().ok()? != size {
        window.set_size(size).ok()?;
        window.set_position(position).ok()?;
    }
    Some(())
}

async fn follow_cursor(window: WebviewWindow) {
    let mut inside = None;
    for tick in 0..=u64::MAX {
        if tick % 50 == 0 {
            place(&window); // a screen may have been added, removed or resized
        }
        if let (Ok(cursor), Ok(origin), Ok(scale)) =
            (window.cursor_position(), window.outer_position(), window.scale_factor())
        {
            let (x, y) = ((cursor.x - origin.x as f64) / scale, (cursor.y - origin.y as f64) / scale);
            let [left, top, right, bottom] = *window.state::<App>().shape.lock().unwrap();
            let now = x >= left && x <= right && y >= top && y <= bottom;
            if inside != Some(now) {
                inside = Some(now);
                let _ = window.set_ignore_cursor_events(!now);
                let _ = window.emit("near", now);
            }
        }
        tokio::time::sleep(Duration::from_millis(60)).await;
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("hook") => {
            let agent = args.next().unwrap_or_default();
            hook::forward(&agent);
            if agent == "antigravity" {
                println!("{{}}"); // it expects an answer, the other agents expect none
            }
            return;
        }
        Some("connect") => return println!("{}", agents::connect_all()),
        _ => {}
    }

    let app = tauri::Builder::default()
        .manage(App {
            settings: Mutex::new(Settings::load()),
            // A redirect could carry the question to a service the user never chose.
            http: reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap(),
            model: Default::default(),
            speaker: Default::default(),
            job: Default::default(),
            seen: Default::default(),
            heard: Default::default(),
            shape: Default::default(),
            complained: Default::default(),
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            change_settings,
            has_key,
            use_api,
            use_speech_api,
            read_aloud,
            local_voices,
            pick_model,
            get_agents,
            connect_agent,
            open_agent_page,
            explain_word,
            get_favorites,
            save_favorites,
            set_shape,
            accept_typing,
            ready,
            quit
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let window = tauri::WebviewWindowBuilder::new(app, "side", Default::default())
                .title("SideLingo")
                .inner_size(WINDOW_WIDTH, 600.0)
                .transparent(true)
                .decorations(false)
                .shadow(false)
                .resizable(false)
                .always_on_top(true)
                .visible_on_all_workspaces(true)
                .skip_taskbar(true)
                .focused(false)
                .focusable(false)
                .accept_first_mouse(true)
                .build()?;
            window.set_ignore_cursor_events(true)?;
            spawn(follow_cursor(window));

            // A Mac tints this black mark to suit the menu bar. Windows would show it black on a dark taskbar.
            #[cfg(target_os = "macos")]
            let tray = TrayIconBuilder::new().icon_templated(tauri::include_image!("icons/tray.png"));
            #[cfg(not(target_os = "macos"))]
            let tray = TrayIconBuilder::new().icon(tauri::include_image!("icons/32x32.png"));
            tray.tooltip("SideLingo")
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button_state: MouseButtonState::Up,
                        button: MouseButton::Left | MouseButton::Right,
                        ..
                    } = event
                    {
                        let _ = tray.app_handle().emit("menu", ());
                    }
                })
                .build(app)?;

            let handle = app.handle().clone();
            spawn(async move {
                let events = handle.clone();
                if let Err(error) = hook::listen(move |event| on_event(&events, event)).await {
                    eprintln!("cannot listen for questions: {error}");
                    handle.exit(1);
                }
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("SideLingo could not start");

    app.run(|app, event| {
        if let tauri::RunEvent::Exit = event {
            let state = app.state::<App>();
            state.cancel_job();
            tauri::async_runtime::block_on(async {
                *state.model.lock().await = None;
                *state.speaker.lock().await = None;
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_change_keeps_the_voice_only_within_its_language() {
        let patch = |value: Value| value.as_object().unwrap().clone();
        let spanish = merge(&Settings::default(), patch(json!({"target": "es", "local_voice": ""}))).unwrap();
        let picked = merge(&spanish, patch(json!({"local_voice": "Rodrigo_es_M_1"}))).unwrap();
        assert_eq!(merge(&picked, patch(json!({"speed": "slow"}))).unwrap().local_voice, "Rodrigo_es_M_1");
        assert_eq!(merge(&picked, patch(json!({"target": "ja"}))).unwrap().local_voice, "");
    }

    #[test]
    fn an_online_service_cannot_be_switched_on_without_a_test() {
        let local = Settings { engine: "local".into(), voice_engine: "system".into(), ..Settings::default() };
        let after =
            merge(&local, json!({"engine": "api", "voice_engine": "api"}).as_object().unwrap().clone()).unwrap();
        assert_eq!((after.engine.as_str(), after.voice_engine.as_str()), ("local", "system"));
    }
}
