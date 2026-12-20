//! Shared (network) folder for jobs and templates — Mac and Windows.
//!
//! The user picks one folder (a mapped drive, a UNC path such as \\server\share\TakeoffDesk,
//! or a mounted volume such as /Volumes/Projects/TakeoffDesk). TakeoffDesk only reads and
//! writes inside that folder, in two sub-folders:
//!   Jobs/*.tdjob        (+ Jobs/*.tdjob.lock while someone has the job open)
//!   Templates/*.tdtpl
//! Writes go to a temporary file first and are then renamed, so a dropped network
//! connection never leaves a half-written job behind.

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};
use tauri::ipc::{InvokeBody, Request, Response};

static ROOT: Mutex<Option<PathBuf>> = Mutex::new(None);
const STALE_MS: u128 = 12 * 60 * 60 * 1000;

fn config_file() -> Option<PathBuf> {
    crate::claude_bridge::home().map(|h| h.join(".takeoffdesk").join("shared.json"))
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn root() -> Result<PathBuf, String> {
    let mut g = ROOT.lock().map_err(|_| "busy".to_string())?;
    if g.is_none() {
        if let Some(cf) = config_file() {
            if let Ok(txt) = fs::read_to_string(cf) {
                if let Ok(v) = serde_json::from_str::<Value>(&txt) {
                    if let Some(p) = v.get("path").and_then(|p| p.as_str()) {
                        *g = Some(PathBuf::from(p));
                    }
                }
            }
        }
    }
    g.clone()
        .ok_or_else(|| "No shared folder chosen yet (Settings › Shared folder)".to_string())
}

/// Only Jobs/<name>.tdjob[.lock] and Templates/<name>.tdtpl — nothing else, no "..".
fn safe(rel: &str) -> Result<PathBuf, String> {
    let p = Path::new(rel);
    let parts: Vec<_> = p.components().collect();
    if parts.len() != 2 {
        return Err("bad shared path".into());
    }
    let (dir, file) = match (&parts[0], &parts[1]) {
        (Component::Normal(d), Component::Normal(f)) => (d.to_string_lossy(), f.to_string_lossy()),
        _ => return Err("bad shared path".into()),
    };
    let lower = file.to_lowercase();
    let ok = match dir.as_ref() {
        "Jobs" => lower.ends_with(".tdjob") || lower.ends_with(".tdjob.lock"),
        "Templates" => lower.ends_with(".tdtpl"),
        _ => false,
    };
    if !ok || file.len() > 160 || file.starts_with('.') {
        return Err("bad shared path".into());
    }
    Ok(root()?.join(dir.as_ref()).join(file.as_ref()))
}

fn who() -> (String, String) {
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_else(|_| "someone".into());
    let mut host = std::env::var("COMPUTERNAME").unwrap_or_default();
    #[cfg(target_os = "macos")]
    if host.is_empty() {
        if let Ok(o) = std::process::Command::new("scutil").args(["--get", "ComputerName"]).output() {
            host = String::from_utf8_lossy(&o.stdout).trim().to_string();
        }
    }
    if host.is_empty() {
        host = std::env::var("HOSTNAME").unwrap_or_else(|_| "this computer".into());
    }
    (user, host)
}

fn read_lock(p: &Path) -> Option<Value> {
    let v: Value = serde_json::from_str(&fs::read_to_string(p).ok()?).ok()?;
    let t = v.get("time").and_then(|t| t.as_u64()).unwrap_or(0) as u128;
    if now_ms().saturating_sub(t) > STALE_MS {
        return None;
    }
    Some(v)
}

fn is_mine(v: &Value) -> bool {
    let (u, h) = who();
    v.get("user").and_then(|x| x.as_str()) == Some(u.as_str())
        && v.get("host").and_then(|x| x.as_str()) == Some(h.as_str())
}

fn write_atomic(target: &Path, data: &[u8]) -> Result<(), String> {
    if let Some(d) = target.parent() {
        fs::create_dir_all(d).map_err(|e| format!("cannot create {}: {e}", d.display()))?;
    }
    let tmp = target.with_extension(format!("tmp{}", now_ms() % 100000));
    fs::write(&tmp, data).map_err(|e| format!("cannot write to the shared folder: {e}"))?;
    fs::rename(&tmp, target).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("cannot save in the shared folder: {e}")
    })
}

fn pct_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[tauri::command]
pub fn shared_get() -> Value {
    match root() {
        Ok(p) => json!({ "path": p.to_string_lossy(), "ok": p.is_dir() }),
        Err(_) => json!({ "path": null, "ok": false }),
    }
}

#[tauri::command]
pub fn shared_set(path: String) -> Result<Value, String> {
    let p = PathBuf::from(path.trim());
    if path.trim().is_empty() {
        if let Some(cf) = config_file() {
            let _ = fs::remove_file(cf);
        }
        *ROOT.lock().map_err(|_| "busy")? = None;
        return Ok(json!({ "path": null, "ok": false }));
    }
    if !p.is_dir() {
        return Err("That folder cannot be reached — check the network drive is connected".into());
    }
    for d in ["Jobs", "Templates"] {
        fs::create_dir_all(p.join(d)).map_err(|e| format!("cannot write in that folder: {e}"))?;
    }
    if let Some(cf) = config_file() {
        if let Some(d) = cf.parent() {
            let _ = fs::create_dir_all(d);
        }
        fs::write(&cf, json!({ "path": p.to_string_lossy() }).to_string()).map_err(|e| e.to_string())?;
    }
    *ROOT.lock().map_err(|_| "busy")? = Some(p.clone());
    Ok(json!({ "path": p.to_string_lossy(), "ok": true }))
}

#[tauri::command]
pub fn shared_list() -> Result<Value, String> {
    let r = root()?;
    if !r.is_dir() {
        return Err("The shared folder cannot be reached — is the network drive connected?".into());
    }
    let mut out = vec![];
    for (dir, ext) in [("Jobs", "tdjob"), ("Templates", "tdtpl")] {
        let Ok(rd) = fs::read_dir(r.join(dir)) else { continue };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !name.to_lowercase().ends_with(&format!(".{ext}")) || name.starts_with('.') {
                continue;
            }
            let md = e.metadata().ok();
            let modified = md
                .as_ref()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            let lock = if dir == "Jobs" {
                read_lock(&r.join(dir).join(format!("{name}.lock")))
            } else {
                None
            };
            let mine = lock.as_ref().map(is_mine).unwrap_or(false);
            out.push(json!({
                "rel": format!("{dir}/{name}"), "name": name, "kind": dir,
                "size": md.map(|m| m.len()).unwrap_or(0), "modified": modified,
                "lock": lock, "mine": mine
            }));
        }
    }
    Ok(Value::Array(out))
}

#[tauri::command]
pub fn shared_read(rel: String) -> Result<Response, String> {
    let p = safe(&rel)?;
    fs::read(&p).map(Response::new).map_err(|e| format!("cannot read {rel}: {e}"))
}

/// Raw bytes in the body; the file name in the "x-name" header (URI-encoded).
#[tauri::command]
pub fn shared_write(request: Request) -> Result<Value, String> {
    let InvokeBody::Raw(data) = request.body() else {
        return Err("expected file bytes".into());
    };
    let name = request
        .headers()
        .get("x-name")
        .and_then(|v| v.to_str().ok())
        .map(pct_decode)
        .ok_or("missing file name")?;
    if name.ends_with(".lock") {
        return Err("bad shared path".into());
    }
    let p = safe(&name)?;
    if name.starts_with("Jobs/") {
        if let Some(l) = read_lock(&PathBuf::from(format!("{}.lock", p.display()))) {
            if !is_mine(&l) {
                return Err(format!(
                    "{} on {} has this job open — save a copy instead",
                    l["user"].as_str().unwrap_or("someone"),
                    l["host"].as_str().unwrap_or("another computer")
                ));
            }
        }
    }
    write_atomic(&p, data)?;
    Ok(json!({ "ok": true, "rel": name, "size": data.len() }))
}

/// Mark a shared job as open on this computer. Returns who has it if it is someone else
/// (unless force is set, which takes the job over).
#[tauri::command]
pub fn shared_lock(rel: String, force: bool) -> Result<Value, String> {
    if !rel.starts_with("Jobs/") {
        return Err("only jobs can be locked".into());
    }
    let p = safe(&format!("{rel}.lock"))?;
    if let Some(l) = read_lock(&p) {
        if !is_mine(&l) && !force {
            return Ok(json!({ "ok": false, "by": l }));
        }
    }
    let (user, host) = who();
    let v = json!({ "user": user, "host": host, "time": now_ms() as u64, "app": "TakeoffDesk" });
    write_atomic(&p, v.to_string().as_bytes())?;
    Ok(json!({ "ok": true, "by": v }))
}

#[tauri::command]
pub fn shared_unlock(rel: String) -> Result<bool, String> {
    let p = safe(&format!("{rel}.lock"))?;
    match fs::read_to_string(&p).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
        Some(v) if is_mine(&v) => Ok(fs::remove_file(&p).is_ok()),
        _ => Ok(false),
    }
}
