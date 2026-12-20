// Excel Live Link: a small HTTPS server on this computer only (https://localhost:47113)
// that serves the TakeoffDesk add-in for Excel (Mac and Windows) and passes its
// requests to the TakeoffDesk window.
//
// Excel's add-in pages must use HTTPS, and Excel for Mac (WebKit) will not let an
// HTTPS page talk to plain http://127.0.0.1. So TakeoffDesk makes its own small
// certificate authority, limited by name constraints to localhost / 127.0.0.1 only,
// and the person approves it once (the same way Microsoft's add-in developer tools
// do). Its private key never leaves ~/.takeoffdesk/excel.
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use tauri::AppHandle;

pub const PORT: u16 = 47113;
const CN: &str = "TakeoffDesk Local Excel Link";

struct State {
    running: bool,
    token: String,
    error: Option<String>,
}
static STATE: OnceLock<Mutex<State>> = OnceLock::new();
fn state() -> &'static Mutex<State> {
    STATE.get_or_init(|| Mutex::new(State { running: false, token: String::new(), error: None }))
}

fn dir() -> Result<PathBuf, String> {
    let d = crate::claude_bridge::home()
        .ok_or("no home folder")?
        .join(".takeoffdesk")
        .join("excel");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

fn random_hex(n: usize) -> String {
    let mut b = vec![0u8; n];
    let _ = getrandom::getrandom(&mut b);
    b.iter().map(|x| format!("{:02x}", x)).collect()
}

struct Certs {
    ca: Vec<u8>,
    srv: Vec<u8>,
    key: Vec<u8>,
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn ensure_certs() -> Result<Certs, String> {
    let d = dir()?;
    let (ca_p, srv_p, key_p, st_p) = (d.join("ca.der"), d.join("server.der"), d.join("server.key.der"), d.join("created.txt"));
    let fresh = std::fs::read_to_string(&st_p)
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .map(|t| now_secs().saturating_sub(t) < 700 * 86400)
        .unwrap_or(false);
    if fresh && ca_p.exists() && srv_p.exists() && key_p.exists() {
        return Ok(Certs {
            ca: std::fs::read(&ca_p).map_err(|e| e.to_string())?,
            srv: std::fs::read(&srv_p).map_err(|e| e.to_string())?,
            key: std::fs::read(&key_p).map_err(|e| e.to_string())?,
        });
    }
    use rcgen::{
        BasicConstraints, CertificateParams, CidrSubnet, DistinguishedName, DnType, ExtendedKeyUsagePurpose,
        GeneralSubtree, IsCa, KeyPair, KeyUsagePurpose, NameConstraints, SanType,
    };
    let now = time::OffsetDateTime::now_utc();
    let ca_key = KeyPair::generate().map_err(|e| e.to_string())?;
    let mut ca = CertificateParams::new(Vec::<String>::new()).map_err(|e| e.to_string())?;
    ca.distinguished_name = DistinguishedName::new();
    ca.distinguished_name.push(DnType::CommonName, CN);
    ca.distinguished_name.push(DnType::OrganizationName, "TakeoffDesk (this computer only)");
    ca.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
    ca.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign, KeyUsagePurpose::DigitalSignature];
    ca.name_constraints = Some(NameConstraints {
        permitted_subtrees: vec![
            GeneralSubtree::DnsName("localhost".to_string()),
            GeneralSubtree::IpAddress(CidrSubnet::V4([127, 0, 0, 1], [255, 255, 255, 255])),
        ],
        excluded_subtrees: vec![],
    });
    ca.not_before = now - time::Duration::days(1);
    ca.not_after = now + time::Duration::days(3650);
    let ca_cert = ca.self_signed(&ca_key).map_err(|e| e.to_string())?;

    let srv_key = KeyPair::generate().map_err(|e| e.to_string())?;
    let mut sp = CertificateParams::new(vec!["localhost".to_string()]).map_err(|e| e.to_string())?;
    sp.subject_alt_names.push(SanType::IpAddress(IpAddr::V4(Ipv4Addr::LOCALHOST)));
    sp.distinguished_name = DistinguishedName::new();
    sp.distinguished_name.push(DnType::CommonName, "localhost");
    sp.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    sp.key_usages = vec![KeyUsagePurpose::DigitalSignature, KeyUsagePurpose::KeyEncipherment];
    sp.not_before = now - time::Duration::days(1);
    sp.not_after = now + time::Duration::days(800);
    let srv_cert = sp.signed_by(&srv_key, &ca_cert, &ca_key).map_err(|e| e.to_string())?;

    let c = Certs { ca: ca_cert.der().to_vec(), srv: srv_cert.der().to_vec(), key: srv_key.serialize_der() };
    std::fs::write(&ca_p, &c.ca).map_err(|e| e.to_string())?;
    std::fs::write(d.join("ca.cer"), &c.ca).map_err(|e| e.to_string())?;
    std::fs::write(d.join("ca.pem"), ca_cert.pem()).map_err(|e| e.to_string())?;
    std::fs::write(d.join("server.pem"), srv_cert.pem()).map_err(|e| e.to_string())?;
    std::fs::write(&srv_p, &c.srv).map_err(|e| e.to_string())?;
    std::fs::write(&key_p, &c.key).map_err(|e| e.to_string())?;
    // the CA key is not kept: a new CA is made (and approved again) when the certificate is renewed
    drop(ca_key);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&key_p, std::fs::Permissions::from_mode(0o600));
    }
    std::fs::write(&st_p, now_secs().to_string()).map_err(|e| e.to_string())?;
    Ok(c)
}

const PANE_HTML: &str = include_str!("../../src/excel/taskpane.html");
const PANE_JS: &str = include_str!("../../src/excel/taskpane.js");
const PANE_CSS: &str = include_str!("../../src/excel/taskpane.css");
const ICON16: &[u8] = include_bytes!("../../src/excel/icon-16.png");
const ICON32: &[u8] = include_bytes!("../../src/excel/icon-32.png");
const ICON64: &[u8] = include_bytes!("../../src/excel/icon-64.png");
const ICON80: &[u8] = include_bytes!("../../src/excel/icon-80.png");

fn find(h: &[u8], n: &[u8]) -> Option<usize> {
    h.windows(n.len()).position(|w| w == n)
}

fn respond<W: Write>(w: &mut W, code: u16, ctype: &str, body: &[u8]) -> std::io::Result<()> {
    let status = match code {
        200 => "OK",
        204 => "No Content",
        403 => "Forbidden",
        404 => "Not Found",
        413 => "Payload Too Large",
        _ => "Error",
    };
    write!(
        w,
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        code,
        status,
        ctype,
        body.len()
    )?;
    w.write_all(body)?;
    w.flush()
}

fn serve(tcp: TcpStream, cfg: Arc<rustls::ServerConfig>, app: AppHandle) -> Result<(), String> {
    tcp.set_read_timeout(Some(Duration::from_secs(20))).map_err(|e| e.to_string())?;
    let conn = rustls::ServerConnection::new(cfg).map_err(|e| e.to_string())?;
    let mut tls = rustls::StreamOwned::new(conn, tcp);
    let mut buf: Vec<u8> = Vec::new();
    let mut tmp = [0u8; 8192];
    let head_end = loop {
        let n = tls.read(&mut tmp).map_err(|e| e.to_string())?;
        if n == 0 {
            return Ok(());
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(p) = find(&buf, b"\r\n\r\n") {
            break p + 4;
        }
        if buf.len() > 65536 {
            return Ok(());
        }
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
    let mut lines = head.split("\r\n");
    let req = lines.next().unwrap_or("").to_string();
    let mut parts = req.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let path = parts.next().unwrap_or("").split('?').next().unwrap_or("").to_string();
    let (mut host, mut len, mut origin, mut token) = (String::new(), 0usize, String::new(), String::new());
    for l in lines {
        if let Some((k, v)) = l.split_once(':') {
            let v = v.trim().to_string();
            match k.trim().to_ascii_lowercase().as_str() {
                "host" => host = v,
                "content-length" => len = v.parse().unwrap_or(0),
                "origin" => origin = v,
                "x-takeoffdesk-token" => token = v,
                _ => {}
            }
        }
    }
    let ok_host = host == format!("localhost:{}", PORT) || host == format!("127.0.0.1:{}", PORT);
    if !ok_host {
        return respond(&mut tls, 403, "text/plain", b"not allowed").map_err(|e| e.to_string());
    }
    if len > 4_000_000 {
        return respond(&mut tls, 413, "text/plain", b"too large").map_err(|e| e.to_string());
    }
    let mut body = buf[head_end..].to_vec();
    while body.len() < len {
        let n = tls.read(&mut tmp).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&tmp[..n]);
    }
    let tok = state().lock().unwrap().token.clone();
    let r = match (method.as_str(), path.as_str()) {
        ("GET", "/") | ("GET", "/excel/") | ("GET", "/excel/taskpane.html") => {
            let html = PANE_HTML.replace("{{TOKEN}}", &tok).replace("{{VERSION}}", env!("CARGO_PKG_VERSION"));
            respond(&mut tls, 200, "text/html; charset=utf-8", html.as_bytes())
        }
        ("GET", "/excel/taskpane.js") => respond(&mut tls, 200, "text/javascript; charset=utf-8", PANE_JS.as_bytes()),
        ("GET", "/excel/taskpane.css") => respond(&mut tls, 200, "text/css; charset=utf-8", PANE_CSS.as_bytes()),
        ("GET", "/excel/icon-16.png") => respond(&mut tls, 200, "image/png", ICON16),
        ("GET", "/excel/icon-32.png") => respond(&mut tls, 200, "image/png", ICON32),
        ("GET", "/excel/icon-64.png") => respond(&mut tls, 200, "image/png", ICON64),
        ("GET", "/excel/icon-80.png") => respond(&mut tls, 200, "image/png", ICON80),
        ("POST", "/api/call") => {
            let same = origin.is_empty()
                || origin == format!("https://localhost:{}", PORT)
                || origin == format!("https://127.0.0.1:{}", PORT);
            if !same || tok.is_empty() || token != tok {
                respond(&mut tls, 403, "application/json", br#"{"error":"not allowed"}"#)
            } else {
                let v: serde_json::Value = serde_json::from_slice(&body).unwrap_or(serde_json::Value::Null);
                let ans = crate::claude_bridge::dispatch(&app, &v);
                respond(&mut tls, 200, "application/json", ans.as_bytes())
            }
        }
        ("OPTIONS", _) => respond(&mut tls, 403, "text/plain", b"not allowed"),
        _ => respond(&mut tls, 404, "text/plain", b"not found"),
    };
    let _ = r;
    tls.conn.send_close_notify();
    let _ = tls.flush();
    Ok(())
}

fn start_server(app: AppHandle) -> Result<(), String> {
    {
        let s = state().lock().unwrap();
        if s.running {
            return Ok(());
        }
    }
    let c = ensure_certs()?;
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let certs = vec![
        rustls::pki_types::CertificateDer::from(c.srv.clone()),
        rustls::pki_types::CertificateDer::from(c.ca.clone()),
    ];
    let key = rustls::pki_types::PrivateKeyDer::Pkcs8(rustls::pki_types::PrivatePkcs8KeyDer::from(c.key.clone()));
    let cfg = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| e.to_string())?
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .map_err(|e| e.to_string())?;
    let cfg = Arc::new(cfg);
    let listener = TcpListener::bind(("127.0.0.1", PORT))
        .map_err(|e| format!("port {} is in use ({}) — is another TakeoffDesk open?", PORT, e))?;
    {
        let mut s = state().lock().unwrap();
        s.running = true;
        s.token = random_hex(24);
        s.error = None;
    }
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let cfg = cfg.clone();
            let app = app.clone();
            std::thread::spawn(move || {
                let _ = serve(stream, cfg, app);
            });
        }
    });
    Ok(())
}

fn run(cmd: &str, args: &[&str]) -> (bool, String) {
    let mut c = std::process::Command::new(cmd);
    c.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    match c.output() {
        Ok(o) => (
            o.status.success(),
            format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)),
        ),
        Err(e) => (false, e.to_string()),
    }
}

#[cfg(target_os = "macos")]
fn is_trusted() -> bool {
    match dir() {
        Ok(d) => run("security", &["verify-cert", "-c", &d.join("server.pem").to_string_lossy(), "-p", "ssl", "-s", "localhost", "-q"]).0,
        Err(_) => false,
    }
}
#[cfg(windows)]
fn is_trusted() -> bool {
    run("certutil", &["-user", "-store", "Root", CN]).0
}
#[cfg(not(any(target_os = "macos", windows)))]
fn is_trusted() -> bool {
    false
}

#[cfg(target_os = "macos")]
fn trust_os(d: &std::path::Path) -> (bool, String) {
    let kc = crate::claude_bridge::home().unwrap_or_default().join("Library/Keychains/login.keychain-db");
    run(
        "security",
        &["add-trusted-cert", "-r", "trustRoot", "-p", "ssl", "-k", &kc.to_string_lossy(), &d.join("ca.pem").to_string_lossy()],
    )
}
#[cfg(windows)]
fn trust_os(d: &std::path::Path) -> (bool, String) {
    run("certutil", &["-user", "-f", "-addstore", "Root", &d.join("ca.cer").to_string_lossy()])
}
#[cfg(not(any(target_os = "macos", windows)))]
fn trust_os(_d: &std::path::Path) -> (bool, String) {
    (false, "Excel add-ins need Excel for Mac or Windows".to_string())
}

#[cfg(target_os = "macos")]
fn install_os(manifest: &str, _mine: &std::path::Path) -> serde_json::Value {
    let wef = crate::claude_bridge::home()
        .unwrap_or_default()
        .join("Library/Containers/com.microsoft.Excel/Data/Documents/wef");
    match std::fs::create_dir_all(&wef).and_then(|_| std::fs::write(wef.join("TakeoffDesk-Excel.xml"), manifest)) {
        Ok(_) => serde_json::json!({ "ok": true, "path": wef.join("TakeoffDesk-Excel.xml").to_string_lossy() }),
        Err(e) => serde_json::json!({ "ok": false, "message": format!("could not write to Excel's add-in folder: {}", e) }),
    }
}
#[cfg(windows)]
fn install_os(_manifest: &str, mine: &std::path::Path) -> serde_json::Value {
    let p = mine.to_string_lossy().to_string();
    let (ok, msg) = run(
        "reg",
        &["add", r"HKCU\Software\Microsoft\Office\16.0\WEF\Developer", "/v", "TakeoffDesk", "/t", "REG_SZ", "/d", &p, "/f"],
    );
    serde_json::json!({ "ok": ok, "path": p, "message": msg.trim() })
}
#[cfg(not(any(target_os = "macos", windows)))]
fn install_os(_manifest: &str, _mine: &std::path::Path) -> serde_json::Value {
    serde_json::json!({ "ok": false, "message": "Excel add-ins need Excel for Mac or Windows" })
}

#[tauri::command(async)]
pub fn excel_start(app: AppHandle) -> serde_json::Value {
    let r = start_server(app);
    let s = state().lock().unwrap();
    serde_json::json!({
        "running": s.running,
        "port": PORT,
        "error": r.err().or(s.error.clone()),
        "trusted": is_trusted(),
        "folder": dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
    })
}

/// Ask the system to trust TakeoffDesk's localhost-only certificate (one approval).
#[tauri::command(async)]
pub fn excel_trust() -> serde_json::Value {
    if let Err(e) = ensure_certs() {
        return serde_json::json!({ "ok": false, "message": e });
    }
    let d = match dir() {
        Ok(d) => d,
        Err(e) => return serde_json::json!({ "ok": false, "message": e }),
    };
    let (ok, msg) = trust_os(&d);
    serde_json::json!({ "ok": ok && is_trusted(), "message": msg.trim() })
}

/// Put the add-in manifest where Excel looks for developer add-ins.
#[tauri::command(async)]
pub fn excel_install(manifest: String) -> serde_json::Value {
    let d = match dir() {
        Ok(d) => d,
        Err(e) => return serde_json::json!({ "ok": false, "message": e }),
    };
    let mine = d.join("TakeoffDesk-Excel.xml");
    if let Err(e) = std::fs::write(&mine, &manifest) {
        return serde_json::json!({ "ok": false, "message": e.to_string() });
    }
    install_os(&manifest, &mine)
}
