//! Downloads the recommended models into the folder where the app looks for them.
use crate::translate::Failure;
use reqwest::{Client, StatusCode, header::RANGE};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The second is a mirror for places that cannot reach the first. The checksums below make both equally safe.
const HOSTS: [&str; 2] = ["https://huggingface.co", "https://hf-mirror.com"];

pub struct Pack {
    pub name: &'static str,
    /// A fixed version, so the checksums stay right when the model is updated.
    source: &'static str,
    /// Name, size and SHA-256. The one the app looks for comes last, so that it is never there without the others.
    files: &'static [(&'static str, u64, &'static str)],
}

pub const TRANSLATION: Pack = Pack {
    name: "Qwen3.5-4B",
    source: "unsloth/Qwen3.5-4B-GGUF/resolve/e87f176479d0855a907a41277aca2f8ee7a09523",
    files: &[(
        "Qwen3.5-4B-Q4_K_M.gguf",
        2_740_937_888,
        "00fe7986ff5f6b463e62455821146049db6f9313603938a70800d1fb69ef11a4",
    )],
};
const KOKORO: Pack = Pack {
    name: "Kokoro-82M",
    source: "ggml-org/Kokoro-82M-GGUF/resolve/ed4a98eab16351c7d803ff011e88267a5b036666",
    files: &[
        ("mmproj-Kokoro-82M-F16.gguf", 208_456_512, "071d20f53b7c5d64b08a24bff5dfb77c2ea0df843a7c6c2356998a735ec6929d"),
        ("Kokoro-82M-F32.gguf", 61_774_240, "be19298184f1a2577eb20e4689f1e2b315cbf474c39e113f192991fef3c85c6e"),
    ],
};
const ZONOS: Pack = Pack {
    name: "ZONOS3-Mini",
    source: "ggml-org/ZONOS3-Mini-GGUF/resolve/932e429e3c75b5eda8325bf9c21f6c3d2b3059e2",
    files: &[
        (
            "mmproj-ZONOS3-Mini-F32.gguf",
            1_142_502_880,
            "aeeb92325b4b6927bef656390b78e1246148065f947d8b59c2663557a809414d",
        ),
        ("ZONOS3-Mini-Q8_0.gguf", 854_726_208, "60568efc88e2f9231f4f5c061e246421f575986642d72ab9ae68f77d6cf76be4"),
    ],
};

/// The best model for reading this language aloud, if there is one.
pub fn voice(language: &str) -> Option<&'static Pack> {
    match language {
        "en" => Some(&KOKORO),
        "zh-Hant" => None,
        _ => Some(&ZONOS),
    }
}

pub fn named(name: &str) -> Option<&'static Pack> {
    [&TRANSLATION, &KOKORO, &ZONOS].into_iter().find(|pack| pack.name == name)
}

impl Pack {
    pub fn size(&self) -> u64 {
        self.files.iter().map(|(_, size, _)| size).sum()
    }

    /// Returns the file the app looks for. `progress` gets the bytes that are there. What an earlier try left is used.
    pub async fn fetch(&self, models: &Path, progress: impl Fn(u64)) -> Result<PathBuf, Failure> {
        let http = Client::builder().connect_timeout(Duration::from_secs(10)).read_timeout(Duration::from_secs(30));
        let http = http.build().map_err(|_| Failure::DownloadFailed)?;
        let folder = models.join(self.name);
        fs::create_dir_all(&folder).map_err(not_saved)?;
        let (mut before, mut file) = (0, PathBuf::new());
        for &(name, size, sum) in self.files {
            file = folder.join(name);
            // A file that is there already may be the user's own, so it is left alone.
            if !file.is_file() {
                let part = folder.join(format!("{name}.part"));
                let mut result = Err(Failure::DownloadFailed);
                for host in HOSTS {
                    let url = format!("{host}/{}/{name}", self.source);
                    result = fetch_file(&http, &url, &part, size, |done| progress(before + done)).await;
                    if result != Err(Failure::DownloadFailed) {
                        break;
                    }
                }
                result?;
                keep(part, file.clone(), sum).await?;
            }
            before += size;
            progress(before);
        }
        Ok(file)
    }
}

fn not_saved(error: io::Error) -> Failure {
    eprintln!("cannot save the model: {error}");
    Failure::NotSaved
}

fn not_fetched(error: reqwest::Error) -> Failure {
    eprintln!("cannot download the model: {error}");
    Failure::DownloadFailed
}

/// Adds to `part` what is missing from it.
async fn fetch_file(http: &Client, url: &str, part: &Path, size: u64, progress: impl Fn(u64)) -> Result<(), Failure> {
    // Not opened for appending: Windows does not let such a file be emptied.
    let mut file = OpenOptions::new().create(true).write(true).truncate(false).open(part).map_err(not_saved)?;
    let mut done = file.seek(SeekFrom::End(0)).map_err(not_saved)?;
    if done == size {
        return Ok(());
    }
    let request = http.get(url).header(RANGE, format!("bytes={done}-"));
    let mut answer = request.send().await.and_then(|answer| answer.error_for_status()).map_err(not_fetched)?;
    if answer.status() != StatusCode::PARTIAL_CONTENT {
        file.set_len(0).and_then(|()| file.rewind()).map_err(not_saved)?; // it sends everything from the start
        done = 0;
    }
    let mut told = Instant::now();
    while let Some(bytes) = answer.chunk().await.map_err(not_fetched)? {
        file.write_all(&bytes).map_err(not_saved)?;
        done += bytes.len() as u64;
        if done > size {
            break;
        }
        if told.elapsed() > Duration::from_millis(200) {
            progress(done);
            told = Instant::now();
        }
    }
    if done == size {
        return Ok(());
    }
    if done > size {
        let _ = fs::remove_file(part); // this is some other file
    }
    Err(Failure::DownloadFailed)
}

/// Gives a finished download its real name, but only when it is exactly the file we know.
async fn keep(part: PathBuf, file: PathBuf, sum: &'static str) -> Result<(), Failure> {
    let check = move || {
        if checksum(&part).map_err(not_saved)? != sum {
            let _ = fs::remove_file(&part);
            return Err(Failure::DownloadFailed);
        }
        fs::rename(&part, &file).map_err(not_saved)
    };
    tauri::async_runtime::spawn_blocking(check).await.unwrap_or(Err(Failure::DownloadFailed))
}

fn checksum(file: &Path) -> io::Result<String> {
    let (mut file, mut sum, mut buffer) = (File::open(file)?, Sha256::new(), vec![0; 1 << 20]);
    loop {
        match file.read(&mut buffer)? {
            0 => return Ok(sum.finalize().iter().map(|byte| format!("{byte:02x}")).collect()),
            read => sum.update(&buffer[..read]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::Mutex;

    /// Answers one request with `reply` and returns what was asked.
    fn serve(reply: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/model", listener.local_addr().unwrap());
        let asked = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 2048];
            let read = stream.read(&mut request).unwrap();
            stream.write_all(reply.as_bytes()).unwrap();
            String::from_utf8_lossy(&request[..read]).to_lowercase()
        });
        (url, asked)
    }

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("sidelingo-{name}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn fetch(url: &str, part: &Path, size: u64) -> Result<(), Failure> {
        tauri::async_runtime::block_on(fetch_file(&Client::new(), url, part, size, |_| ()))
    }

    #[test]
    fn a_download_goes_on_where_it_stopped() {
        let folder = folder("resume");
        let part = folder.join("model.part");
        fs::write(&part, "hello").unwrap();
        let (url, asked) = serve("HTTP/1.1 206 Partial Content\r\ncontent-length: 6\r\n\r\n world");
        assert_eq!(fetch(&url, &part, 11), Ok(()));
        assert!(asked.join().unwrap().contains("range: bytes=5-"));
        assert_eq!(fs::read_to_string(&part).unwrap(), "hello world");

        // This server knows no ranges and starts again.
        fs::write(&part, "hello").unwrap();
        let (url, _asked) = serve("HTTP/1.1 200 OK\r\ncontent-length: 11\r\n\r\nhello world");
        assert_eq!(fetch(&url, &part, 11), Ok(()));
        assert_eq!(fs::read_to_string(&part).unwrap(), "hello world");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_broken_download_is_kept_and_a_wrong_file_is_not() {
        let folder = folder("broken");
        let (part, file) = (folder.join("model.part"), folder.join("model"));
        let (url, _asked) = serve("HTTP/1.1 206 Partial Content\r\ncontent-length: 5\r\n\r\nhello");
        assert_eq!(fetch(&url, &part, 11), Err(Failure::DownloadFailed));
        assert_eq!(fs::read_to_string(&part).unwrap(), "hello");
        let (url, _asked) = serve("HTTP/1.1 404 Not Found\r\ncontent-length: 4\r\n\r\nnope");
        assert_eq!(fetch(&url, &part, 11), Err(Failure::DownloadFailed));
        assert_eq!(fs::read_to_string(&part).unwrap(), "hello");

        let wrong = tauri::async_runtime::block_on(keep(part.clone(), file.clone(), "another sum"));
        assert_eq!((wrong, part.exists(), file.exists()), (Err(Failure::DownloadFailed), false, false));
        fs::write(&part, "hello").unwrap();
        let sum = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
        assert_eq!(tauri::async_runtime::block_on(keep(part, file.clone(), sum)), Ok(()));
        assert_eq!(fs::read_to_string(file).unwrap(), "hello");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn files_that_are_there_are_left_alone() {
        let models = folder("there");
        fs::create_dir_all(models.join(KOKORO.name)).unwrap();
        for (name, ..) in KOKORO.files {
            fs::write(models.join(KOKORO.name).join(name), "mine").unwrap();
        }
        let told = Mutex::new(0);
        let file = tauri::async_runtime::block_on(KOKORO.fetch(&models, |done| *told.lock().unwrap() = done)).unwrap();
        assert_eq!((fs::read_to_string(&file).unwrap().as_str(), *told.lock().unwrap()), ("mine", KOKORO.size()));
        assert!(file.ends_with(crate::local_model::KOKORO));
        fs::remove_dir_all(models).unwrap();
    }

    #[test]
    fn models_land_where_the_app_looks_for_them() {
        let place = |pack: &Pack| format!("{}/{}", pack.name, pack.files.last().unwrap().0);
        assert_eq!(place(&KOKORO), crate::local_model::KOKORO);
        assert_eq!(place(&ZONOS), crate::local_model::ZONOS);
        assert!(crate::settings::Settings::default().model_path.ends_with(place(&TRANSLATION)));
    }
}
