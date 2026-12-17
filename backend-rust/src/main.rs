use axum::{
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

#[derive(Serialize, Deserialize, Clone)]
struct AppConfig {
    watched_folder: String,
    compression_quality: u8,
    weather_sync_enabled: bool,
    location: String,
}

struct AppState {
    config: Mutex<AppConfig>,
    processed_count: Mutex<usize>,
    bytes_saved: Mutex<u64>,
}

#[tokio::main]
async fn main() {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber).expect("setting default subscriber failed");

    info!("Starting PhotoC Rust Backend...");

    let state = Arc::new(AppState {
        config: Mutex::new(AppConfig {
            watched_folder: "./sample_photos".to_string(),
            compression_quality: 85,
            weather_sync_enabled: true,
            location: "San Francisco".to_string(),
        }),
        processed_count: Mutex::new(0),
        bytes_saved: Mutex::new(0),
    });

    let app = Router::new()
        .route("/api/health", get(health_check))
        .route("/api/config", get(get_config).post(update_config))
        .route("/api/stats", get(get_stats))
        .route("/api/weather-optimize", post(weather_optimize))
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    info!("PhotoC Rust server listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> &'static str {
    "PhotoC Rust Backend OK"
}

async fn get_config(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
) -> Json<AppConfig> {
    let cfg = state.config.lock().await;
    Json(cfg.clone())
}

async fn update_config(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
    Json(new_config): Json<AppConfig>,
) -> Json<AppConfig> {
    let mut cfg = state.config.lock().await;
    *cfg = new_config.clone();
    info!("Updated PhotoC configuration");
    Json(new_config)
}

#[derive(Serialize)]
struct StatsResponse {
    processed_count: usize,
    bytes_saved: u64,
}

async fn get_stats(
    axum::extract::State(state): axum::extract::State<Arc<AppState>>,
) -> Json<StatsResponse> {
    let count = *state.processed_count.lock().await;
    let saved = *state.bytes_saved.lock().await;
    Json(StatsResponse {
        processed_count: count,
        bytes_saved: saved,
    })
}

#[derive(Deserialize)]
struct WeatherRequest {
    location: String,
}

#[derive(Serialize)]
struct WeatherOptimizeResponse {
    location: String,
    temperature_c: f32,
    ambient_condition: String,
    recommended_quality: u8,
    message: String,
}

async fn weather_optimize(
    Json(payload): Json<WeatherRequest>,
) -> Json<WeatherOptimizeResponse> {
    info!("Performing 'aeather' ambient weather optimization for {}", payload.location);
    Json(WeatherOptimizeResponse {
        location: payload.location,
        temperature_c: 21.5,
        ambient_condition: "Clear / Indoor Wi-Fi Optimal".to_string(),
        recommended_quality: 85,
        message: "Ambient conditions optimal for lossless/high-fidelity background photo sync.".to_string(),
    })
}
