//! Runs llama.cpp's server for the on-device models. It speaks the same API as the online services.
use crate::translate::{Endpoint, Failure};
use serde_json::Map;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

pub const KOKORO: &str = "Kokoro-82M/Kokoro-82M-F32.gguf";
pub const ZONOS: &str = "ZONOS3-Mini/ZONOS3-Mini-Q8_0.gguf";

pub fn folder() -> PathBuf {
    dirs::home_dir().unwrap_or_default().join("models")
}

/// The file in ~/models that reads this language aloud, and whether it has a native voice for it.
pub fn voice_model(language: &str) -> Option<(PathBuf, bool)> {
    let found = |file| Some(folder().join(file)).filter(|file| file.is_file());
    match language {
        "en" => found(KOKORO).or_else(|| found(ZONOS)).map(|file| (file, true)),
        "fr" | "de" | "es" | "it" | "pt" | "zh" | "ko" => found(ZONOS).map(|file| (file, true)),
        // It speaks these with a voice borrowed from another language, maybe with an accent.
        "ja" | "ru" | "ar" | "vi" | "th" => found(ZONOS).map(|file| (file, false)),
        _ => None,
    }
}

/// ZONOS names its voices like "Seoyeon_ko_F_1", Kokoro like "af_heart".
pub fn is_zonos(voice: &str) -> bool {
    voice.contains("_F_") || voice.contains("_M_")
}

pub struct LocalModel {
    file: PathBuf,
    child: Child,
    port: u16,
    key: String,
    used: Instant,
}

/// A loaded model holds on to gigabytes of memory and never quite rests.
const IDLE: Duration = Duration::from_secs(10 * 60);

/// What to type to install llama.cpp, unless it is there.
pub fn missing_server() -> Option<&'static str> {
    let command = if cfg!(windows) { "winget install llama.cpp" } else { "brew install llama.cpp" };
    find_server().is_none().then_some(command)
}

fn find_server() -> Option<PathBuf> {
    let name = if cfg!(windows) { "llama-server.exe" } else { "llama-server" };
    // Apps opened from the Finder do not see Homebrew's folders in PATH.
    let extra = ["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from);
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path).chain(extra).map(|dir| dir.join(name)).find(|file| file.is_file())
}

/// Models that make sound come in two files. The second one sits next to the first.
fn second_half(model: &Path) -> Option<PathBuf> {
    let files = std::fs::read_dir(model.parent()?).ok()?.flatten().map(|file| file.path());
    files.into_iter().find(|file| {
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        name.starts_with("mmproj") && name.ends_with(".gguf")
    })
}

impl LocalModel {
    pub async fn start(model: &Path, http: &reqwest::Client) -> Result<Self, Failure> {
        if !model.is_file() {
            return Err(Failure::ModelMissing);
        }
        let server = find_server().ok_or(Failure::ServerMissing)?;
        let free_port = || Some(std::net::TcpListener::bind("127.0.0.1:0").ok()?.local_addr().ok()?.port());
        let port = free_port().ok_or(Failure::ModelFailed)?;
        let mut key = [0u8; 16];
        getrandom::fill(&mut key).map_err(|_| Failure::ModelFailed)?;
        let key: String = key.iter().map(|byte| format!("{byte:02x}")).collect();

        // The shell stops the server when our end of its stdin closes, so a crash leaves nothing running.
        #[cfg(unix)]
        let mut command = {
            let mut shell = Command::new("/bin/sh");
            shell.arg("-c").arg(
                r#"exec 3<&0; "$0" "$@" </dev/null & p=$!; { cat <&3 >/dev/null; kill $p; } 2>/dev/null & wait $p"#,
            );
            shell.arg(server);
            shell
        };
        // shortcut: on Windows a crash leaves the server running, use a job object if that shows up.
        #[cfg(windows)]
        let mut command = {
            use std::os::windows::process::CommandExt;
            let mut command = Command::new(server);
            command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
            command
        };
        let child = command
            .arg("--model")
            .arg(model)
            .args(["--host", "127.0.0.1", "--port", &port.to_string()])
            .args(["--ctx-size", "4096", "--parallel", "1", "--n-gpu-layers", "99", "--cache-ram", "0", "--jinja"])
            .args(second_half(model).iter().flat_map(|file| [OsStr::new("--mmproj"), file.as_os_str()]))
            // Questions must not end up in logs or in the server's own pages.
            .args(["--log-disable", "--no-slots", "--no-ui", "--offline"])
            .env("LLAMA_API_KEY", &key)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| Failure::ModelFailed)?;

        let started = Instant::now();
        let mut model = Self { file: model.into(), child, port, key, used: started };
        while started.elapsed() < Duration::from_secs(60) && model.is_running() {
            let health = http.get(format!("http://127.0.0.1:{port}/health")).send().await;
            if health.is_ok_and(|answer| answer.status().is_success()) {
                return Ok(model);
            }
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
        Err(Failure::ModelFailed)
    }

    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub fn runs(&mut self, file: &Path) -> bool {
        self.file == file && self.is_running()
    }

    /// The names of the voices a speech model comes with.
    pub async fn voices(&self, http: &reqwest::Client) -> Option<Vec<String>> {
        let request = http.get(format!("http://127.0.0.1:{}/props", self.port)).bearer_auth(&self.key);
        let props: serde_json::Value = request.send().await.ok()?.json().await.ok()?;
        serde_json::from_value(props["voices"].clone()).ok()
    }

    /// Nobody has asked for it in a while.
    pub fn is_idle(&self) -> bool {
        self.used.elapsed() > IDLE
    }

    pub fn endpoint(&mut self) -> Endpoint {
        self.used = Instant::now();
        Endpoint {
            url: format!("http://127.0.0.1:{}/v1", self.port),
            key: self.key.clone(),
            model: "local".into(),
            extra: Map::new(),
        }
    }
}

impl Drop for LocalModel {
    fn drop(&mut self) {
        #[cfg(windows)]
        let _ = self.child.kill();
        drop(self.child.stdin.take());
        let _ = self.child.wait();
    }
}
