use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::{fs, io, path::PathBuf};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Empty until the interface fills in the system's language on first launch.
    pub native: String,
    pub target: String,
    pub ui: String,
    pub level: String,
    /// Also look for mistakes in what the user writes in the language they learn.
    pub correct: bool,
    pub speed: String,
    pub sound: bool,
    pub paused: bool,
    /// "local" or "api"
    pub engine: String,
    pub api_url: String,
    pub api_model: String,
    /// What this model needs to answer without reasoning first.
    pub api_extra: Map<String, Value>,
    pub model_path: PathBuf,
    /// "system", "local" or "api"
    pub voice_engine: String,
    /// The chosen voice for each engine. Empty means the usual one for the language.
    pub system_voice: String,
    pub local_voice: String,
    pub speech_url: String,
    pub speech_model: String,
    pub speech_voice: String,
    /// Azure Speech region, such as `eastus`. Other services leave this unused.
    pub speech_region: String,
    pub top: f64,
}

impl Default for Settings {
    fn default() -> Self {
        let model_path = dirs::home_dir().unwrap_or_default().join("models/Qwen3.5-4B/Qwen3.5-4B-Q4_K_M.gguf");
        Self {
            native: String::new(),
            target: "en".into(),
            ui: "auto".into(),
            level: "natural".into(),
            correct: false,
            speed: "normal".into(),
            sound: true,
            paused: false,
            engine: if model_path.is_file() { "local" } else { "api" }.into(),
            api_url: String::new(),
            api_model: String::new(),
            api_extra: Map::new(),
            model_path,
            voice_engine: if crate::local_model::voice_model("en").is_some() { "local" } else { "system" }.into(),
            system_voice: String::new(),
            local_voice: String::new(),
            speech_url: String::new(),
            speech_model: String::new(),
            speech_voice: String::new(),
            speech_region: "eastus".into(),
            top: 170.0,
        }
    }
}

/// Holds the settings, the saved sentences and the hook socket. Only this user may open it.
pub fn dir() -> PathBuf {
    let dir = dirs::config_dir().unwrap_or_default().join("SideLingo");
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        let _ = fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir);
        let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700));
    }
    #[cfg(windows)]
    let _ = fs::create_dir_all(&dir);
    dir
}

impl Settings {
    pub fn load() -> Self {
        let saved = fs::read(dir().join("settings.json")).ok();
        saved.and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
    }

    pub fn save(&self) -> io::Result<()> {
        let path = dir().join("settings.json");
        let draft = path.with_extension("tmp");
        fs::write(&draft, serde_json::to_vec_pretty(self)?)?;
        fs::rename(draft, path)
    }
}

/// Each service has its own key, so changing the address never sends one service another's key.
fn key_entry(url: &str) -> keyring::Result<keyring::Entry> {
    let url = reqwest::Url::parse(url.trim()).ok();
    let service = url.map(|url| url.origin().ascii_serialization()).unwrap_or_default();
    keyring::Entry::new("SideLingo", &format!("api-key {service}"))
}

pub fn api_key(url: &str) -> Option<String> {
    key_entry(url).and_then(|entry| entry.get_password()).ok()
}

pub fn save_api_key(url: &str, key: &str) -> keyring::Result<()> {
    key_entry(url)?.set_password(key)
}
