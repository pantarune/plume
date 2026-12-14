//! plume-server: Axum + SQLite backend. Serves the Leptos server functions under `/api` and the
//! Trunk-built frontend (with a single-page-app fallback) for everything else.
//!
//! Environment:
//!   DATABASE_URL  sqlite file URL         (default: sqlite://plume.db)
//!   SITE_ROOT     directory with index.html (default: dist)
//!   PORT          listen port             (default: 8080)

#[path = "../api.rs"]
mod api;
mod db;
#[path = "../seed.rs"]
#[allow(dead_code)]
mod seed;

use std::str::FromStr;

use axum::Router;
use axum::routing::post;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use tower_http::compression::CompressionLayer;
use tower_http::services::{ServeDir, ServeFile};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://plume.db".into());
    let site = std::env::var("SITE_ROOT").unwrap_or_else(|_| "dist".into());
    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8080);

    let options = SqliteConnectOptions::from_str(&db_url)?
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal);
    let pool = SqlitePoolOptions::new().max_connections(8).connect_with(options).await?;
    db::migrate_and_seed(&pool).await?;
    db::init(pool);

    let index = ServeFile::new(format!("{site}/index.html"));
    let app = Router::new()
        .route(
            "/api/{*fn_name}",
            post(leptos_axum::handle_server_fns).get(leptos_axum::handle_server_fns),
        )
        .fallback_service(ServeDir::new(&site).fallback(index))
        .layer(CompressionLayer::new());

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    println!("plume-server listening on http://0.0.0.0:{port} (site: {site}, db: {db_url})");
    axum::serve(listener, app).with_graceful_shutdown(shutdown()).await?;
    Ok(())
}

async fn shutdown() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = term => {} }
}
