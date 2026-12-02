use std::{
    net::SocketAddr,
    sync::{Arc, Mutex},
};

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use city_of_fortune::game::{ActionResult, GameState};
use rand::Rng;
use serde::{Deserialize, Serialize};
use tower_http::services::ServeDir;

#[derive(Clone)]
struct AppState {
    game: Arc<Mutex<GameState>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RollRequest {
    tutorial: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PropertyRequest {
    property_id: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct JobRequest {
    job_index: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ApiResult {
    state: GameState,
    ok: bool,
    message: String,
    roll: Option<u8>,
    landed: Option<usize>,
    rent: i32,
}

impl ApiResult {
    fn new(state: GameState, result: ActionResult) -> Self {
        Self {
            state,
            ok: result.ok,
            message: result.message,
            roll: result.roll,
            landed: result.landed,
            rent: result.rent,
        }
    }
}

#[derive(Serialize)]
struct Health {
    ok: bool,
    backend: &'static str,
}

async fn health() -> Json<Health> {
    Json(Health {
        ok: true,
        backend: "rust",
    })
}

async fn get_state(State(app): State<AppState>) -> Json<GameState> {
    let game = app.game.lock().expect("game state lock poisoned");
    Json(game.clone())
}

async fn reset(State(app): State<AppState>) -> Json<GameState> {
    let mut game = app.game.lock().expect("game state lock poisoned");
    *game = GameState::new();
    Json(game.clone())
}

async fn roll(State(app): State<AppState>, Json(request): Json<RollRequest>) -> Json<ApiResult> {
    let mut game = app.game.lock().expect("game state lock poisoned");
    let die = if request.tutorial.unwrap_or(false) {
        1
    } else {
        rand::rng().random_range(1..=6)
    };
    let result = game.roll_player(die);
    Json(ApiResult::new(game.clone(), result))
}

async fn buy(State(app): State<AppState>, Json(request): Json<PropertyRequest>) -> Json<ApiResult> {
    let mut game = app.game.lock().expect("game state lock poisoned");
    let result = game.buy_property("player", request.property_id);
    Json(ApiResult::new(game.clone(), result))
}

async fn upgrade(
    State(app): State<AppState>,
    Json(request): Json<PropertyRequest>,
) -> Json<ApiResult> {
    let mut game = app.game.lock().expect("game state lock poisoned");
    let result = game.upgrade_property("player", request.property_id);
    Json(ApiResult::new(game.clone(), result))
}

async fn job(State(app): State<AppState>, Json(request): Json<JobRequest>) -> Json<ApiResult> {
    let mut game = app.game.lock().expect("game state lock poisoned");
    let result = game.run_job("player", request.job_index);
    Json(ApiResult::new(game.clone(), result))
}

async fn end_turn(State(app): State<AppState>) -> Json<ApiResult> {
    let mut game = app.game.lock().expect("game state lock poisoned");
    let die = rand::rng().random_range(1..=6);
    let result = game.end_turn(die);
    Json(ApiResult::new(game.clone(), result))
}

async fn api_not_found() -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::NOT_FOUND,
        Json(serde_json::json!({"error": "Unknown API route"})),
    )
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app_state = AppState {
        game: Arc::new(Mutex::new(GameState::new())),
    };
    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/state", get(get_state))
        .route("/api/reset", post(reset))
        .route("/api/roll", post(roll))
        .route("/api/buy", post(buy))
        .route("/api/upgrade", post(upgrade))
        .route("/api/job", post(job))
        .route("/api/end-turn", post(end_turn))
        .route("/api/{*path}", get(api_not_found))
        .fallback_service(ServeDir::new(".").append_index_html_on_directories(true))
        .with_state(app_state);

    let address = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind(address).await?;
    println!("City of Fortune Rust backend listening at http://{address}");
    println!("Static files are served from the project directory.");
    axum::serve(listener, app).await?;
    Ok(())
}
