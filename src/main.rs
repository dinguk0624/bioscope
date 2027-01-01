mod collector;
mod models;

use std::net::{SocketAddr, UdpSocket};
use std::sync::Arc;
use std::time::Duration;

use axum::{
    Json, Router,
    extract::{
        Query, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{HeaderMap, StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use clap::{Parser, Subcommand};
use qrcode::{QrCode, render::svg};
use serde::Deserialize;
use serde_json::json;
use sysinfo::{Components, System};
use tokio::sync::Mutex;

use crate::collector::{
    HardwareSensorProbe, collect_system_snapshot, collect_telemetry, format_snapshot_markdown,
    trigger_boot_next, trigger_reboot_to_uefi,
};
use crate::models::{BootNextRequest, RebootRequest, SystemSnapshot};

const INDEX_HTML: &str = include_str!("../web/index.html");
const STYLES_CSS: &str = include_str!("../web/styles.css");
const APP_JS: &str = include_str!("../web/app.js");

#[derive(Parser, Debug)]
#[command(
    name = "bioscope",
    version,
    about = "Inspect your Windows/Linux BIOS/UEFI & hardware in an interactive browser interface or from the CLI."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Port to bind the local HTTP server to
    #[arg(short, long, default_value_t = 8080)]
    port: u16,

    /// Host interface to bind to (overridden to 0.0.0.0 when --lan is used)
    #[arg(long, default_value = "127.0.0.1")]
    host: String,

    /// Expose on your local Wi-Fi/LAN for Phone/Tablet Second Screen telemetry HUD
    #[arg(long, default_value_t = false)]
    lan: bool,

    /// Optional access PIN (4-8 digits) to protect API/WebSocket when --lan is enabled
    #[arg(long)]
    pin: Option<String>,

    /// Run with realistic demo hardware/BIOS data instead of scanning the host machine
    #[arg(long, default_value_t = false)]
    demo: bool,

    /// Do not automatically open the default web browser on startup
    #[arg(long, default_value_t = false)]
    no_open: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Scan host BIOS/UEFI & hardware from the terminal without starting the web server
    Scan {
        /// Output full JSON snapshot to stdout
        #[arg(long, default_value_t = false)]
        json: bool,

        /// Output a ready-to-paste Markdown spec table (for GitHub, Reddit, Discord)
        #[arg(long, default_value_t = false)]
        markdown: bool,

        /// Use realistic demo hardware profile
        #[arg(long, default_value_t = false)]
        demo: bool,
    },
}

#[derive(Debug, Deserialize, Default)]
struct AuthQuery {
    pin: Option<String>,
    hud: Option<u8>,
}

struct AppState {
    demo_mode: bool,
    port: u16,
    lan_enabled: bool,
    lan_ip: String,
    lan_url: String,
    pin: Option<String>,
    snapshot: Mutex<SystemSnapshot>,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    if let Some(Commands::Scan {
        json: as_json,
        markdown,
        demo,
    }) = cli.command
    {
        run_cli_scan(as_json, markdown, demo || cli.demo);
        return;
    }

    let bind_host = if cli.lan {
        "0.0.0.0".to_string()
    } else {
        cli.host.clone()
    };

    let lan_ip = detect_lan_ip().unwrap_or_else(|| "127.0.0.1".to_string());
    let local_url = format!("http://127.0.0.1:{}", cli.port);
    let lan_url = format!("http://{}:{}", lan_ip, cli.port);

    let snapshot = collect_system_snapshot(cli.demo);
    let mode_label = snapshot.source_mode.clone();
    let scan_ms = snapshot.scan_duration_ms;
    let hw_count = snapshot.hardware_devices.len();
    let audit_grade = snapshot.audit.grade.clone();
    let oem_label = snapshot.detected_oem_label.clone();

    let state = Arc::new(AppState {
        demo_mode: cli.demo,
        port: cli.port,
        lan_enabled: cli.lan || bind_host == "0.0.0.0",
        lan_ip,
        lan_url: lan_url.clone(),
        pin: cli.pin.clone(),
        snapshot: Mutex::new(snapshot),
    });

    let app = Router::new()
        .route("/", get(serve_index))
        .route("/styles.css", get(serve_css))
        .route("/app.js", get(serve_js))
        .route("/api/health", get(api_health))
        .route("/api/lan-info", get(api_lan_info))
        .route("/api/qr.svg", get(api_qr_svg))
        .route("/api/system", get(api_system))
        .route("/api/refresh", get(api_refresh))
        .route("/api/reboot-uefi", post(api_reboot_uefi))
        .route("/api/boot-next", post(api_boot_next))
        .route("/ws/telemetry", get(ws_telemetry))
        .with_state(state);

    let addr: SocketAddr = format!("{}:{}", bind_host, cli.port)
        .parse()
        .expect("Invalid host or port");

    println!("====================================================");
    println!("  BIOScope v{} — Firmware & Hardware Inspector", env!("CARGO_PKG_VERSION"));
    println!("  Mode      : {} ({} devices in {} ms)", mode_label.to_uppercase(), hw_count, scan_ms);
    println!("  BIOS Skin : {} (Auto-Matched)", oem_label);
    println!("  Audit     : Firmware Health Grade {}", audit_grade);
    println!("  Local URL : {}", local_url);
    if cli.lan || bind_host == "0.0.0.0" {
        println!("  LAN / HUD : {}?hud=1", lan_url);
    }
    if cli.pin.is_some() {
        println!("  Security  : PIN protection ENABLED");
    }
    println!("  Shortcuts : Arrows, Enter, F1, F6 (Audio), F7 (BIOS Skin), F8 (CRT), F10");
    println!("====================================================");

    if !cli.no_open {
        let _ = open::that(&local_url);
    }

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");

    axum::serve(listener, app)
        .await
        .expect("BIOScope server exited unexpectedly");
}

fn run_cli_scan(as_json: bool, markdown: bool, demo: bool) {
    let snap = collect_system_snapshot(demo);
    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&snap).expect("Failed to serialize snapshot")
        );
        return;
    }
    if markdown {
        println!("{}", format_snapshot_markdown(&snap));
        return;
    }

    println!("BIOScope v{} — CLI Hardware & Firmware Scan", env!("CARGO_PKG_VERSION"));
    println!("Host       : {} ({})", snap.hostname, snap.os_name);
    println!("BIOS       : {} v{} ({}, {})", snap.bios.vendor, snap.bios.version, snap.bios.firmware_type, snap.bios.release_date);
    println!("Baseboard  : {} {}", snap.baseboard.manufacturer, snap.baseboard.product);
    println!("OEM Skin   : {} [{}]", snap.detected_oem_label, snap.detected_oem_theme);
    println!("Processor  : {} ({}C / {}T, Socket {})", snap.cpu.brand, snap.cpu.physical_cores, snap.cpu.logical_threads, snap.cpu.socket);
    println!("Memory     : {:.1} GB ({} slot(s) reported)", snap.memory.total_mb as f64 / 1024.0, snap.memory.slots.len());
    println!("Security   : Secure Boot: {} | TPM: {} | Virt: {}", snap.security.secure_boot, snap.security.tpm_status, snap.security.virtualization);
    println!("Audit      : Grade {} ({}/100) — {}", snap.audit.grade, snap.audit.score, snap.audit.summary);
    println!("Scanned    : {} devices, {} SMBIOS structures in {} ms", snap.hardware_devices.len(), snap.smbios_tables.len(), snap.scan_duration_ms);
}

fn detect_lan_ip() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    if ip.is_loopback() {
        None
    } else {
        Some(ip.to_string())
    }
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    let a = a.as_bytes();
    let b = b.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn is_allowed_host(state: &AppState, host: &str) -> bool {
    let h = host.trim().to_ascii_lowercase();
    let p = state.port;
    let mut allowed = vec![
        format!("127.0.0.1:{p}"),
        format!("localhost:{p}"),
        format!("[::1]:{p}"),
    ];
    if p == 80 {
        allowed.push("127.0.0.1".to_string());
        allowed.push("localhost".to_string());
        allowed.push("[::1]".to_string());
    }
    if state.lan_enabled {
        let lan = state.lan_ip.to_ascii_lowercase();
        allowed.push(format!("{lan}:{p}"));
        if p == 80 {
            allowed.push(lan);
        }
    }
    allowed.iter().any(|a| a == &h)
}

fn verify_request_origin(state: &AppState, headers: &HeaderMap) -> bool {
    if let Some(host) = headers.get(header::HOST).and_then(|v| v.to_str().ok())
        && !is_allowed_host(state, host)
    {
        return false;
    }

    if let Some(origin) = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) {
        let trimmed = origin.trim();
        let authority = trimmed
            .strip_prefix("http://")
            .or_else(|| trimmed.strip_prefix("https://"));
        match authority {
            Some(host) => return is_allowed_host(state, host),
            None => return false,
        }
    }

    true
}

fn verify_pin(state: &AppState, headers: &HeaderMap, query: &AuthQuery) -> bool {
    let Some(ref expected) = state.pin else {
        return true;
    };
    if let Some(hdr) = headers.get("x-bioscope-pin").and_then(|v| v.to_str().ok())
        && constant_time_eq(hdr, expected)
    {
        return true;
    }
    if let Some(ref qpin) = query.pin
        && constant_time_eq(qpin, expected)
    {
        return true;
    }
    false
}

fn forbidden_origin_response() -> Response {
    (
        StatusCode::FORBIDDEN,
        Json(json!({ "ok": false, "error": "Cross-origin or untrusted Host request blocked" })),
    )
        .into_response()
}

fn unauthorized_response() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({ "ok": false, "error": "PIN required", "pin_required": true })),
    )
        .into_response()
}

async fn serve_index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn serve_css() -> Response {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        STYLES_CSS,
    )
        .into_response()
}

async fn serve_js() -> Response {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/javascript; charset=utf-8")],
        APP_JS,
    )
        .into_response()
}

async fn api_health(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let snap = state.snapshot.lock().await;
    Json(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
        "source_mode": snap.source_mode,
        "platform": snap.platform,
        "scan_duration_ms": snap.scan_duration_ms,
        "hardware_devices": snap.hardware_devices.len(),
        "audit_grade": snap.audit.grade,
        "lan_enabled": state.lan_enabled,
        "pin_required": state.pin.is_some()
    }))
}

async fn api_lan_info(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let hud_url = format!("{}?hud=1", state.lan_url);
    Json(json!({
        "lan_enabled": state.lan_enabled,
        "lan_url": state.lan_url,
        "hud_url": hud_url,
        "pin_required": state.pin.is_some()
    }))
}

async fn api_qr_svg(
    State(state): State<Arc<AppState>>,
    Query(query): Query<AuthQuery>,
) -> Response {
    let target = if query.hud.unwrap_or(1) == 1 {
        format!("{}?hud=1", state.lan_url)
    } else {
        state.lan_url.clone()
    };

    let svg_markup = match QrCode::new(target.as_bytes()) {
        Ok(code) => code
            .render::<svg::Color>()
            .min_dimensions(220, 220)
            .dark_color(svg::Color("#111114"))
            .light_color(svg::Color("#ffffff"))
            .build(),
        Err(_) => "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"220\" height=\"220\"></svg>".to_string(),
    };

    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "image/svg+xml; charset=utf-8")],
        svg_markup,
    )
        .into_response()
}

async fn api_system(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(query): Query<AuthQuery>,
) -> Response {
    if !verify_request_origin(&state, &headers) {
        return forbidden_origin_response();
    }
    if !verify_pin(&state, &headers, &query) {
        return unauthorized_response();
    }
    let snap = state.snapshot.lock().await;
    Json(snap.clone()).into_response()
}

async fn api_refresh(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(query): Query<AuthQuery>,
) -> Response {
    if !verify_request_origin(&state, &headers) {
        return forbidden_origin_response();
    }
    if !verify_pin(&state, &headers, &query) {
        return unauthorized_response();
    }
    let demo = state.demo_mode;
    let fresh = tokio::task::spawn_blocking(move || collect_system_snapshot(demo))
        .await
        .unwrap_or_else(|_| collect_system_snapshot(true));
    let mut snap = state.snapshot.lock().await;
    *snap = fresh.clone();
    Json(fresh).into_response()
}

async fn api_reboot_uefi(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(query): Query<AuthQuery>,
    Json(payload): Json<RebootRequest>,
) -> Response {
    if !verify_request_origin(&state, &headers) {
        return forbidden_origin_response();
    }
    if !verify_pin(&state, &headers, &query) {
        return unauthorized_response();
    }
    if !payload.confirm {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "message": "Explicit confirmation required." })),
        )
            .into_response();
    }

    let (ok, message) = trigger_reboot_to_uefi(state.demo_mode);
    (StatusCode::OK, Json(json!({ "ok": ok, "message": message }))).into_response()
}

async fn api_boot_next(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(query): Query<AuthQuery>,
    Json(payload): Json<BootNextRequest>,
) -> Response {
    if !verify_request_origin(&state, &headers) {
        return forbidden_origin_response();
    }
    if !verify_pin(&state, &headers, &query) {
        return unauthorized_response();
    }
    if !payload.confirm {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "message": "Explicit confirmation required." })),
        )
            .into_response();
    }

    let (ok, message) = trigger_boot_next(&payload.entry_id, state.demo_mode);
    (StatusCode::OK, Json(json!({ "ok": ok, "message": message }))).into_response()
}

async fn ws_telemetry(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(query): Query<AuthQuery>,
    ws: WebSocketUpgrade,
) -> Response {
    if !verify_request_origin(&state, &headers) {
        return forbidden_origin_response();
    }
    if !verify_pin(&state, &headers, &query) {
        return unauthorized_response();
    }
    ws.on_upgrade(handle_telemetry_socket).into_response()
}

async fn handle_telemetry_socket(mut socket: WebSocket) {
    let mut sys = System::new_all();
    let mut components = Components::new_with_refreshed_list();
    let mut probe = HardwareSensorProbe::default();
    let mut tick: u64 = 0;

    loop {
        let frame = collect_telemetry(&mut sys, &mut components, &mut probe, tick);
        tick = tick.wrapping_add(1);

        match serde_json::to_string(&frame) {
            Ok(payload) => {
                if socket.send(Message::Text(payload.into())).await.is_err() {
                    break;
                }
            }
            Err(_) => break,
        }

        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    fn test_state(lan_enabled: bool, pin: Option<&str>) -> AppState {
        AppState {
            demo_mode: true,
            port: 8080,
            lan_enabled,
            lan_ip: "192.168.1.42".to_string(),
            lan_url: "http://192.168.1.42:8080".to_string(),
            pin: pin.map(str::to_string),
            snapshot: Mutex::new(crate::collector::build_demo_snapshot()),
        }
    }

    #[test]
    fn origin_and_host_validation_blocks_dns_rebinding_and_cswsh() {
        let local_only = test_state(false, None);
        let mut h = HeaderMap::new();
        h.insert(header::HOST, HeaderValue::from_static("127.0.0.1:8080"));
        h.insert(header::ORIGIN, HeaderValue::from_static("http://127.0.0.1:8080"));
        assert!(verify_request_origin(&local_only, &h));

        // Cross-site WebSocket / fetch from an external site must be rejected
        h.insert(header::ORIGIN, HeaderValue::from_static("https://evil.example"));
        assert!(!verify_request_origin(&local_only, &h));

        // Null origin (sandboxed iframe / file://) must be rejected
        h.insert(header::ORIGIN, HeaderValue::from_static("null"));
        assert!(!verify_request_origin(&local_only, &h));

        // DNS rebinding via untrusted Host header must be rejected
        let mut rebind = HeaderMap::new();
        rebind.insert(header::HOST, HeaderValue::from_static("rebind.attacker.test:8080"));
        assert!(!verify_request_origin(&local_only, &rebind));

        // LAN IP rejected when --lan is off, allowed when --lan is on
        let mut lan = HeaderMap::new();
        lan.insert(header::HOST, HeaderValue::from_static("192.168.1.42:8080"));
        lan.insert(header::ORIGIN, HeaderValue::from_static("http://192.168.1.42:8080"));
        assert!(!verify_request_origin(&local_only, &lan));

        let lan_on = test_state(true, Some("4821"));
        assert!(verify_request_origin(&lan_on, &lan));
    }

    #[test]
    fn pin_verification_requires_exact_match() {
        let state = test_state(true, Some("4821"));
        let empty = HeaderMap::new();
        assert!(!verify_pin(&state, &empty, &AuthQuery::default()));
        assert!(!verify_pin(&state, &empty, &AuthQuery { pin: Some("4820".to_string()), hud: None }));
        assert!(verify_pin(&state, &empty, &AuthQuery { pin: Some("4821".to_string()), hud: None }));

        let mut hdrs = HeaderMap::new();
        hdrs.insert("x-bioscope-pin", HeaderValue::from_static("4821"));
        assert!(verify_pin(&state, &hdrs, &AuthQuery::default()));
    }
}
