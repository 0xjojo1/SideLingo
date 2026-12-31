//! Carries a hook event from the coding agent to the running app. Nothing is stored on the way.
use std::io::{Read, Write};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt};

const MAX_EVENT: u64 = 1 << 20;

#[cfg(unix)]
fn address() -> std::path::PathBuf {
    crate::settings::dir().join("hook.sock")
}
#[cfg(windows)]
fn address() -> String {
    format!(r"\\.\pipe\sidelingo-{}", std::env::var("USERNAME").unwrap_or_default())
}

/// Runs inside the agent's hook, which may say whose it is. Whatever goes wrong, the agent must not notice.
pub fn forward(agent: &str) {
    let mut event = format!("{agent}\n").into_bytes();
    let _ = std::io::stdin().take(MAX_EVENT).read_to_end(&mut event);
    #[cfg(unix)]
    let app = std::os::unix::net::UnixStream::connect(address()).inspect(|app| {
        let _ = app.set_write_timeout(Some(Duration::from_millis(500)));
    });
    #[cfg(windows)]
    let app = std::fs::OpenOptions::new().write(true).open(address());
    if let Ok(mut app) = app {
        let _ = app.write_all(&event);
    }
}

async fn read_event(stream: impl AsyncRead + Unpin) -> Option<Vec<u8>> {
    let mut event = Vec::new();
    let mut stream = stream.take(MAX_EVENT);
    let read = tokio::time::timeout(Duration::from_secs(2), stream.read_to_end(&mut event)).await;
    matches!(read, Ok(Ok(_))).then_some(event)
}

/// Fails when another copy of the app is already listening.
#[cfg(unix)]
pub async fn listen(on_event: impl Fn(Vec<u8>)) -> std::io::Result<()> {
    let address = address();
    if std::os::unix::net::UnixStream::connect(&address).is_ok() {
        return Err(std::io::ErrorKind::AddrInUse.into());
    }
    let _ = std::fs::remove_file(&address);
    let listener = tokio::net::UnixListener::bind(&address)?;
    loop {
        let (stream, _) = listener.accept().await?;
        if let Some(event) = read_event(stream).await {
            on_event(event);
        }
    }
}

#[cfg(windows)]
pub async fn listen(on_event: impl Fn(Vec<u8>)) -> std::io::Result<()> {
    use tokio::net::windows::named_pipe::ServerOptions;
    let mut server = ServerOptions::new().first_pipe_instance(true).create(address())?;
    loop {
        server.connect().await?;
        let client = std::mem::replace(&mut server, ServerOptions::new().create(address())?);
        if let Some(event) = read_event(client).await {
            on_event(event);
        }
    }
}
