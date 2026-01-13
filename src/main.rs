use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Redirect},
    routing::{get, post},
    Json, Router,
};
use rand::{distributions::Alphanumeric, Rng};
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

#[derive(Clone)]
struct AppState {
    redis_client: redis::Client,
}

#[tokio::main]
async fn main() {
    
    let client = redis::Client::open("redis://127.0.0.1/").expect("Invalid Redis URL");
    

    let state = AppState { redis_client: client };

    let app = Router::new()
        .route("/", get(root))
        .route("/shorten", post(shorten_url))
        .route("/:id", get(redirect_url))
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    "System Online."
}

#[derive(Deserialize)]
struct CreateRequest {
    url: String,
}

#[derive(Serialize)]
struct CreateResponse {
    short_url: String,
    id: String,
}

async fn shorten_url(
    State(state): State<AppState>,
    Json(payload): Json<CreateRequest>,
) -> Result<Json<CreateResponse>, StatusCode> {
    let mut conn = state.redis_client.get_multiplexed_async_connection().await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut attempts = 0;

loop {
    let len = if attempts < 6 { 6 + attempts } else { 12 };
    
    let id: String = rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(len)
        .map(char::from)
        .collect();

    let result: Option<()> = redis::cmd("SET")
        .arg(&id)
        .arg(&payload.url)
        .arg("NX") 
        .arg("EX").arg(86400) 
        .query_async(&mut conn)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    match result {
        Some(_) => {
            println!("Generated ID: {} (Attempts: {})", id, attempts + 1);
            return Ok(Json(CreateResponse {
                short_url: format!("http://localhost:3000/{}", id),
                id,
            }));
        }
        None => {
            println!("Collision on ID: {}! Increasing length...", id);
            attempts += 1;
            
            if attempts > 10 {
                return Err(StatusCode::INTERNAL_SERVER_ERROR);
            }
            continue;
        }
    }
}
}

async fn redirect_url(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, StatusCode> {
    
    let mut conn = state.redis_client.get_multiplexed_async_connection().await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let target_url: String = conn.get(&id).await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok(Redirect::to(&target_url))
}