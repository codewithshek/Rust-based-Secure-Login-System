mod auth;
mod db;
mod models;

use crate::auth::{create_jwt, hash_password, verify_password};
use crate::db::{init_db, create_user, get_user_by_username};
use crate::models::{LoginRequest, RegisterRequest, AuthResponse, User};
use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use sqlx::{Pool, Sqlite};
use std::net::SocketAddr;
use tower_http::services::ServeDir;
use tower_http::cors::{Any, CorsLayer};

#[derive(Clone)]
struct AppState {
    pool: Pool<Sqlite>,
}

#[tokio::main]
async fn main() {
    // Initialize DB
    let pool = init_db().await;
    let state = AppState { pool };

    // CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Build router
    let app = Router::new()
        .route("/api/register", post(register))
        .route("/api/login", post(login))
        .route("/api/me", get(get_me))
        .nest_service("/", ServeDir::new("static")) // Serve frontend files
        .layer(cors)
        .with_state(state);

    // Run server
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Server running at http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, String)> {
    if payload.username.is_empty() || payload.password.len() < 4 {
        return Err((StatusCode::BAD_REQUEST, "Invalid input".into()));
    }

    if get_user_by_username(&state.pool, &payload.username).await.is_some() {
        return Err((StatusCode::CONFLICT, "User already exists".into()));
    }

    let hashed = hash_password(&payload.password);
    create_user(&state.pool, &payload.username, &hashed)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let token = create_jwt(&payload.username);
    Ok(Json(AuthResponse {
        token,
        username: payload.username,
    }))
}

async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, String)> {
    let user = get_user_by_username(&state.pool, &payload.username)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "Invalid credentials".into()))?;

    if !verify_password(&payload.password, &user.password_hash) {
        return Err((StatusCode::UNAUTHORIZED, "Invalid credentials".into()));
    }

    let token = create_jwt(&payload.username);
    Ok(Json(AuthResponse {
        token,
        username: payload.username,
    }))
}

async fn get_me(
    headers: axum::http::HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let auth_header = headers
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or((StatusCode::UNAUTHORIZED, "Missing token".into()))?;

    if !auth_header.starts_with("Bearer ") {
        return Err((StatusCode::UNAUTHORIZED, "Invalid token format".into()));
    }

    let token = &auth_header[7..];
    let claims = auth::validate_jwt(token)
        .ok_or((StatusCode::UNAUTHORIZED, "Invalid or expired token".into()))?;

    Ok(Json(serde_json::json!({ "username": claims.sub })))
}
