use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::process::Command;

const PROTOCOL_VERSION: &str = "1";
const SOCKET_NAME: &str = "picker.sock";

pub fn socket_path() -> PathBuf {
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR")
        .or_else(|_| std::env::var("HOME").map(|h| format!("{h}/.cache")));
    match runtime_dir {
        Ok(dir) => PathBuf::from(dir).join(SOCKET_NAME),
        Err(_) => PathBuf::from(SOCKET_NAME),
    }
}

pub fn run_daemon() -> Result<(), String> {
    let path = socket_path();
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| format!("Failed to remove stale socket: {e}"))?;
    }

    let listener =
        UnixListener::bind(&path).map_err(|e| format!("Failed to bind socket at {}: {e}", path.display()))?;

    eprintln!("picker daemon: listening on {}", path.display());

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Err(e) = handle_client(stream) {
                    eprintln!("picker daemon: error handling client: {e}");
                }
            }
            Err(e) => {
                eprintln!("picker daemon: accept error: {e}");
            }
        }
    }

    let _ = std::fs::remove_file(&path);
    Ok(())
}

fn handle_client(mut stream: UnixStream) -> Result<(), String> {
    let mut buf = [0u8; 256];
    let n = stream
        .read(&mut buf)
        .map_err(|e| format!("read error: {e}"))?;

    let msg = std::str::from_utf8(&buf[..n]).unwrap_or("").trim();

    match msg {
        "pick" => {
            let exe = std::env::current_exe().map_err(|e| format!("cannot get exe path: {e}"))?;
            let output = Command::new(&exe)
                .arg("--pick-output")
                .output()
                .map_err(|e| format!("failed to spawn picker: {e}"))?;

            let result = String::from_utf8_lossy(&output.stdout).trim().to_string();
            let response = format!("OK {PROTOCOL_VERSION} {result}\n");
            stream
                .write_all(response.as_bytes())
                .map_err(|e| format!("write error: {e}"))?;
        }
        "ping" => {
            let response = format!("PONG {PROTOCOL_VERSION}\n");
            stream
                .write_all(response.as_bytes())
                .map_err(|e| format!("write error: {e}"))?;
        }
        _ => {
            let response = "ERR unknown command\n".to_string();
            stream
                .write_all(response.as_bytes())
                .map_err(|e| format!("write error: {e}"))?;
        }
    }

    Ok(())
}

pub fn send_pick(socket: &PathBuf) -> Result<String, String> {
    let mut stream =
        UnixStream::connect(socket).map_err(|e| format!("cannot connect to daemon: {e}"))?;

    stream
        .write_all(b"pick")
        .map_err(|e| format!("write error: {e}"))?;

    stream
        .shutdown(std::net::Shutdown::Write)
        .map_err(|e| format!("shutdown error: {e}"))?;

    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .map_err(|e| format!("read error: {e}"))?;

    let response = response.trim();
    if let Some(hex) = response.strip_prefix("OK ") {
        let hex = hex.trim_start_matches(PROTOCOL_VERSION).trim();
        Ok(hex.to_string())
    } else {
        Err(format!("unexpected response: {response}"))
    }
}

pub fn send_ping(socket: &PathBuf) -> Result<(), String> {
    let mut stream =
        UnixStream::connect(socket).map_err(|e| format!("cannot connect to daemon: {e}"))?;

    stream
        .write_all(b"ping")
        .map_err(|e| format!("write error: {e}"))?;

    stream
        .shutdown(std::net::Shutdown::Write)
        .map_err(|e| format!("shutdown error: {e}"))?;

    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .map_err(|e| format!("read error: {e}"))?;

    let response = response.trim();
    if response.starts_with("PONG") {
        Ok(())
    } else {
        Err(format!("unexpected response: {response}"))
    }
}