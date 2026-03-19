use sqlx::{sqlite::SqlitePoolOptions, Pool, Sqlite};
use std::env;
use crate::models::User;
use uuid::Uuid;

pub async fn init_db() -> Pool<Sqlite> {
    let database_url = env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:users.db".to_string());
    
    // Create the database file if it doesn't exist
    if !std::path::Path::new("users.db").exists() {
        std::fs::File::create("users.db").expect("Failed to create database file");
    }

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to database");

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS users (
            id TEXT PRIMARY KEY,
            username TEXT NOT NULL UNIQUE,
            password_hash TEXT NOT NULL
        )",
    )
    .execute(&pool)
    .await
    .expect("Failed to create table");

    pool
}

pub async fn get_user_by_username(pool: &Pool<Sqlite>, username: &str) -> Option<User> {
    sqlx::query_as::<_, User>("SELECT id, username, password_hash FROM users WHERE username = ?")
        .bind(username)
        .fetch_optional(pool)
        .await
        .unwrap_or(None)
}

pub async fn create_user(pool: &Pool<Sqlite>, username: &str, password_hash: &str) -> Result<(), sqlx::Error> {
    let id = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO users (id, username, password_hash) VALUES (?, ?, ?)")
        .bind(id)
        .bind(username)
        .bind(password_hash)
        .execute(pool)
        .await?;
    Ok(())
}
