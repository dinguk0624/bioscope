mod collector;
mod models;

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::{
    Json, Router,
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use clap::Parser;
use serde_json::json;
use sysinfo::{Components, System};
use tokio::sync::Mutex;

use crate::collector::{
    HardwareSensorProbe, collect_system_snapshot, collect_telemetry, trigger_reboot_to_uefi,
};
use crate::models::{RebootRequest, SystemSnapshot};

const INDEX_HTML: &str = include_str!("../web/index.html");
const STYLES_CSS: &str = include_str!("../web/styles.css");
const APP_JS: &str = include_str!("../web/app.js");

#[derive(Parser, Debug)]
#[command(
    name = "bioscope",
    version,
    about = "Inspect your Windows BIOS/UEFI & hardware in a realistic interactive browser BIOS/UEFI interface."
)]
struct Cli {
    /// Port to bind the local HTTP server to
    #[arg(short, long, default_value_t = 8080)]
    port: u16,

    /// Host interface to bind to
    #[arg(long, default_value = "127.0.0.1")]
    host: String,

    /// Run with realistic demo hardware/BIOS data instead of scanning the host machine
    #[arg(long, default_value_t = false)]
    demo: bool,

    /// Do not automatically open the default web browser on startup
    #[arg(long, default_value_t = false)]
    no_open: bool,
}

struct AppState {
    demo_mode: bool,
    snapshot: Mutex<SystemSnapshot>,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let snapshot = collect_system_snapshot(cli.demo);
    let mode_label = snapshot.source_mode.clone();
    let scan_ms = snapshot.scan_duration_ms;
    let hw_count = snapshot.hardware_devices.len();
    let audit_grade = snapshot.audit.grade.clone();

    let state = Arc::new(AppState {
        demo_mode: cli.demo,
        snapshot: Mutex::new(snapshot),
    });

    let app = Router::new()
        .route("/", get(serve_index))
        .route("/styles.css", get(serve_css))
        .route("/app.js", get(serve_js))
        .route("/api/health", get(api_health))
        .route("/api/system", get(api_system))
        .route("/api/refresh", get(api_refresh))
        .route("/api/reboot-uefi", post(api_reboot_uefi))
        .route("/ws/telemetry", get(ws_telemetry))
        .with_state(state);

    let addr: SocketAddr = format!("{}:{}", cli.host, cli.port)
        .parse()
        .expect("Invalid host or port");

    let url = format!("http://{}:{}", cli.host, cli.port);
    println!("====================================================");
    println!("  BIOScope v{} — Browser BIOS/UEFI Inspector", env!("CARGO_PKG_VERSION"));
    println!("  Mode      : {} (Scanned {} devices in {} ms)", mode_label.to_uppercase(), hw_count, scan_ms);
    println!("  Audit     : Firmware Health Grade {}", audit_grade);
    println!("  Local URL : {}", url);
    println!("  Shortcuts : Arrows, Enter, F1, F7 (Theme), F8 (CRT), F10");
    println!("====================================================");

    if !cli.no_open {
        let _ = open::that(&url);
    }

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");

    axum::serve(listener, app)
        .await
        .expect("BIOScope server exited unexpectedly");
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
        "audit_grade": snap.audit.grade
    }))
}

async fn api_system(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let snap = state.snapshot.lock().await;
    Json(snap.clone())
}

async fn api_refresh(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let demo = state.demo_mode;
    let fresh = tokio::task::spawn_blocking(move || collect_system_snapshot(demo))
        .await
        .unwrap_or_else(|_| collect_system_snapshot(true));
    let mut snap = state.snapshot.lock().await;
    *snap = fresh.clone();
    Json(fresh)
}

async fn api_reboot_uefi(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<RebootRequest>,
) -> impl IntoResponse {
    if !payload.confirm {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "message": "Explicit confirmation required." })),
        );
    }

    let (ok, message) = trigger_reboot_to_uefi(state.demo_mode);
    let status = if ok { StatusCode::OK } else { StatusCode::OK };
    (status, Json(json!({ "ok": ok, "message": message })))
}

async fn ws_telemetry(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(handle_telemetry_socket)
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
