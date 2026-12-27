// TakeoffDesk desktop shell. The whole app lives in ../src/index.html;
// this opens it in a native window, adds Save dialogs + file writing, and
// hands over files the user opens from Explorer / Finder (double-clicking a
// .tdjob job, or "Open with TakeoffDesk" on a drawing).
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{Emitter, Manager};

mod claude_bridge;
mod excel_link;
mod shared;
mod native_pdf;

const OPENABLE: &[&str] = &[
    "tdjob", "swiftjob", "pdf", "tif", "tiff", "png", "jpg", "jpeg", "webp",
];

#[derive(Default)]
struct Opened {
    pending: Mutex<Vec<String>>,
    allowed: Mutex<Vec<String>>,
}

/// Keep only existing files with a type TakeoffDesk can open.
fn openable(args: Vec<String>, cwd: Option<&Path>) -> Vec<String> {
    args.into_iter()
        .filter(|a| !a.starts_with('-'))
        .map(|a| {
            let p = PathBuf::from(&a);
            match cwd {
                Some(dir) if p.is_relative() => dir.join(p),
                _ => p,
            }
        })
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| OPENABLE.contains(&e.to_ascii_lowercase().as_str()))
                    .unwrap_or(false)
        })
        .map(|p| p.to_string_lossy().into_owned())
        .collect()
}

/// Queue files for the page and tell it to pick them up.
fn hand_over(app: &tauri::AppHandle, files: Vec<String>) {
    if files.is_empty() {
        return;
    }
    if let Ok(mut q) = app.state::<Opened>().pending.lock() {
        q.extend(files);
    }
    let _ = app.emit("open-files", ());
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// Paths waiting to be opened; the page reads each one with `read_opened`.
#[tauri::command]
fn opened_files(state: tauri::State<'_, Opened>) -> Vec<String> {
    let list: Vec<String> = match state.pending.lock() {
        Ok(mut q) => std::mem::take(&mut *q),
        Err(_) => Vec::new(),
    };
    if let Ok(mut a) = state.allowed.lock() {
        a.extend(list.iter().cloned());
    }
    list
}

/// Bytes of a file the user opened from the operating system (only those).
#[tauri::command]
fn read_opened(path: String, state: tauri::State<'_, Opened>) -> Result<tauri::ipc::Response, String> {
    let ok = state
        .allowed
        .lock()
        .map(|a| a.contains(&path))
        .unwrap_or(false);
    if !ok {
        return Err("not a file opened from the system".into());
    }
    std::fs::read(&path)
        .map(tauri::ipc::Response::new)
        .map_err(|e| e.to_string())
}

/// The accent colour chosen in System Settings > Appearance (Mac) or
/// Settings > Personalisation > Colours (Windows), as #RRGGBB.
#[tauri::command(async)]
#[allow(unreachable_code)]
fn system_accent() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let code: Option<i32> = std::process::Command::new("defaults")
            .args(["read", "-g", "AppleAccentColor"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse().ok());
        let hex = match code {
            Some(-1) => "#8C8C8C",
            Some(0) => "#E0383E",
            Some(1) => "#F7821B",
            Some(2) => "#E5A800",
            Some(3) => "#62BA46",
            Some(5) => "#953D96",
            Some(6) => "#F74F9E",
            _ => "#007AFF",
        };
        return Some(hex.to_string());
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let out = std::process::Command::new("reg")
            .args(["query", r"HKCU\Software\Microsoft\Windows\DWM", "/v", "AccentColor"])
            .creation_flags(0x0800_0000)
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        let v = text.split_whitespace().find(|t| t.starts_with("0x"))?;
        let n = u32::from_str_radix(v.trim_start_matches("0x"), 16).ok()?;
        let (r, g, b) = (n & 0xff, (n >> 8) & 0xff, (n >> 16) & 0xff);
        return Some(format!("#{:02X}{:02X}{:02X}", r, g, b));
    }
    None
}

/// Where the current desktop picture is kept, if it is a picture file.
#[allow(unreachable_code)]
fn wallpaper_path() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "macos")]
    {
        // NSWorkspace answers without asking for permission to control other apps.
        let js = "ObjC.import('AppKit');var u=$.NSWorkspace.sharedWorkspace.desktopImageURLForScreen($.NSScreen.mainScreen);u.isNil()?'':ObjC.unwrap(u.path)";
        let out = std::process::Command::new("osascript")
            .args(["-l", "JavaScript", "-e", js])
            .output()
            .ok()?;
        let p = std::path::PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
        return if p.is_file() { Some(p) } else { None };
    }
    #[cfg(target_os = "windows")]
    {
        // Windows keeps a copy of the picture it is showing here.
        let base = std::env::var_os("APPDATA")?;
        let p = std::path::PathBuf::from(base).join(r"Microsoft\Windows\Themes\TranscodedWallpaper");
        return if p.is_file() { Some(p) } else { None };
    }
    None
}

/// Changes when the desktop picture changes, so it is read again only then.
#[tauri::command(async)]
fn desktop_wallpaper_sig() -> String {
    let Some(p) = wallpaper_path() else {
        return String::new();
    };
    let t = std::fs::metadata(&p)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{}|{}", p.display(), t)
}

/// The desktop picture itself, for Settings > Appearance. Empty when there is none.
#[tauri::command(async)]
#[allow(unused_mut)]
fn desktop_wallpaper() -> tauri::ipc::Response {
    let mut bytes = Vec::new();
    if let Some(p) = wallpaper_path() {
        #[cfg(target_os = "macos")]
        {
            // Mac pictures are often HEIC and very large: make a JPEG of screen size.
            let tmp = std::env::temp_dir().join(format!("takeoffdesk-wall-{}.jpg", std::process::id()));
            let ok = std::process::Command::new("sips")
                .args(["-s", "format", "jpeg", "-Z", "2560"])
                .arg(&p)
                .arg("--out")
                .arg(&tmp)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false);
            if ok {
                bytes = std::fs::read(&tmp).unwrap_or_default();
            }
            let _ = std::fs::remove_file(&tmp);
        }
        let small = std::fs::metadata(&p).map(|m| m.len() < 60_000_000).unwrap_or(false);
        if bytes.is_empty() && small {
            bytes = std::fs::read(&p).unwrap_or_default();
        }
    }
    tauri::ipc::Response::new(bytes)
}

const KEY_SERVICE: &str = "TakeoffDesk";
const KEY_ACCOUNT: &str = "anthropic-api-key";

fn key_entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new(KEY_SERVICE, KEY_ACCOUNT).map_err(|e| e.to_string())
}

/// The Claude API key from the Mac Keychain / Windows Credential Manager.
#[tauri::command(async)]
fn ai_key_get() -> Result<Option<String>, String> {
    match key_entry()?.get_password() {
        Ok(k) => Ok(Some(k)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command(async)]
fn ai_key_set(key: String) -> Result<(), String> {
    key_entry()?.set_password(&key).map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn ai_key_delete() -> Result<(), String> {
    match key_entry()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let first = openable(std::env::args().skip(1).collect(), None);
    let app = tauri::Builder::default()
        // A second launch (double-clicking another job) passes its files to the open window.
        .plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
            let files = openable(argv.into_iter().skip(1).collect(), Some(Path::new(&cwd)));
            if files.is_empty() {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.show();
                    let _ = w.unminimize();
                    let _ = w.set_focus();
                }
            } else {
                hand_over(app, files);
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(Opened {
            pending: Mutex::new(first),
            allowed: Mutex::new(Vec::new()),
        })
        .invoke_handler(tauri::generate_handler![
            opened_files,
            read_opened,
            system_accent,
            desktop_wallpaper,
            desktop_wallpaper_sig,
            ai_key_get,
            ai_key_set,
            ai_key_delete,
            claude_bridge::claude_bridge_reply,
            claude_bridge::claude_bridge_info,
            excel_link::excel_start,
            excel_link::excel_trust,
            excel_link::excel_install,
            shared::shared_get,
            shared::shared_set,
            shared::shared_list,
            shared::shared_read,
            shared::shared_write,
            shared::shared_lock,
            shared::shared_unlock,
            native_pdf::pdf_native_open,
            native_pdf::pdf_native_render,
            native_pdf::pdf_native_close
        ])
        .setup(|app| {
            claude_bridge::start(app.handle().clone());
            // The page shows the window when its opening picture is ready, so it never opens
            // empty. If the page cannot do that, the window is shown anyway.
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(5));
                if let Some(w) = handle.get_webview_window("main") {
                    if !w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false) {
                        let _ = w.show();
                    }
                }
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while running TakeoffDesk");

    app.run(|_app, _event| {
        // macOS delivers Finder double-clicks as an Opened event, not as arguments.
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Opened { urls } = _event {
            let files: Vec<String> = urls
                .into_iter()
                .filter_map(|u| u.to_file_path().ok())
                .map(|p| p.to_string_lossy().into_owned())
                .collect();
            hand_over(_app, openable(files, None));
        }
    });
}
