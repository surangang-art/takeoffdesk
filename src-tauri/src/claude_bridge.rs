// Private local connection for the TakeoffDesk plugin in Claude Desktop / Claude Code.
//
// TakeoffDesk listens on 127.0.0.1 (this computer only) on a free port and writes the
// port and a random secret key to ~/.takeoffdesk/claude-bridge.json, readable only by
// the user. The plugin reads that file and sends tool requests with the key. Each
// request is handed to the TakeoffDesk window, which answers through
// `claude_bridge_reply`.
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

static WAITING: OnceLock<Mutex<HashMap<u64, Sender<String>>>> = OnceLock::new();
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn waiting() -> &'static Mutex<HashMap<u64, Sender<String>>> {
    WAITING.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

pub fn bridge_file() -> Option<PathBuf> {
    home().map(|h| h.join(".takeoffdesk").join("claude-bridge.json"))
}

fn new_key() -> String {
    let mut bytes = [0u8; 24];
    if getrandom::getrandom(&mut bytes).is_err() {
        // Fallback that is still unpredictable enough for a key that only works on this computer.
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        for (i, b) in bytes.iter_mut().enumerate() {
            *b = ((t >> ((i % 16) * 8)) as u8) ^ (std::process::id() as u8).wrapping_mul(i as u8 + 1);
        }
    }
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

/// Start listening in the background. Safe to call once at startup.
pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let listener = match TcpListener::bind("127.0.0.1:0") {
            Ok(l) => l,
            Err(_) => return,
        };
        let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
        let key = new_key();
        if let Some(file) = bridge_file() {
            if let Some(dir) = file.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let body = serde_json::json!({
                "port": port,
                "token": key,
                "pid": std::process::id(),
                "app": "TakeoffDesk",
                "version": env!("CARGO_PKG_VERSION")
            })
            .to_string();
            let _ = std::fs::write(&file, body);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600));
            }
        }
        for stream in listener.incoming().flatten() {
            let app = app.clone();
            let key = key.clone();
            std::thread::spawn(move || {
                let _ = handle(stream, &app, &key);
            });
        }
    });
}

fn handle(mut stream: TcpStream, app: &AppHandle, key: &str) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(15)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    let mut length = 0usize;
    let mut auth = String::new();
    let mut from_browser = false;
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header)? == 0 {
            break;
        }
        let header = header.trim_end();
        if header.is_empty() {
            break;
        }
        if let Some((k, v)) = header.split_once(':') {
            match k.trim().to_ascii_lowercase().as_str() {
                "content-length" => length = v.trim().parse().unwrap_or(0),
                "authorization" => auth = v.trim().to_string(),
                // Web pages always send Origin; the plugin never does.
                "origin" => from_browser = true,
                _ => {}
            }
        }
    }
    if length > 4_000_000 {
        return reply(&mut stream, 413, r#"{"error":"request too large"}"#);
    }
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body)?;
    if from_browser || auth != format!("Bearer {}", key) || !request_line.starts_with("POST /call ") {
        return reply(&mut stream, 403, r#"{"error":"not allowed"}"#);
    }
    let request: serde_json::Value = serde_json::from_slice(&body).unwrap_or(serde_json::Value::Null);
    let answer = dispatch(app, &request);
    reply(&mut stream, 200, &answer)
}

/// Hand one tool request to the TakeoffDesk window and wait for its answer.
pub fn dispatch(app: &AppHandle, request: &serde_json::Value) -> String {
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    let (tx, rx) = channel();
    waiting().lock().unwrap().insert(id, tx);
    let _ = app.emit(
        "claude-bridge-call",
        serde_json::json!({ "id": id, "name": request.get("name"), "args": request.get("args") }),
    );
    let answer = rx
        .recv_timeout(Duration::from_secs(120))
        .unwrap_or_else(|_| r#"{"error":"TakeoffDesk did not answer in time"}"#.to_string());
    waiting().lock().unwrap().remove(&id);
    answer
}

fn reply(stream: &mut TcpStream, code: u16, body: &str) -> std::io::Result<()> {
    let status = match code {
        200 => "OK",
        403 => "Forbidden",
        413 => "Payload Too Large",
        _ => "Error",
    };
    write!(
        stream,
        "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        status,
        body.len(),
        body
    )?;
    stream.flush()
}

/// The TakeoffDesk window sends its answer to a plugin request here.
#[tauri::command]
pub fn claude_bridge_reply(id: u64, result: String) {
    if let Some(tx) = waiting().lock().unwrap().remove(&id) {
        let _ = tx.send(result);
    }
}

/// Where the connection details are kept (shown in the setup window).
#[tauri::command]
pub fn claude_bridge_info() -> Option<String> {
    bridge_file().map(|p| p.to_string_lossy().into_owned())
}
