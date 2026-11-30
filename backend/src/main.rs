use axum::{extract::State, routing::get, Json, Router};
use serde_json::{json, Value};
use sqlx::{postgres::PgPoolOptions, PgPool};
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    let database_url = std::env::var("DATABASE_URL")?;
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    // Connexion à PostgreSQL + exécution des migrations (dossier ./migrations)
    let db = PgPoolOptions::new().connect(&database_url).await?;
    sqlx::migrate!("./migrations").run(&db).await?;

    // Ajoutez vos routes ici
    let api = Router::new().route("/health", get(health));

    let app = Router::new()
        .nest("/api", api)
        .with_state(db)
        .layer(CorsLayer::permissive()); // dev uniquement

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    tracing::info!("API sur http://localhost:{port}/api");
    axum::serve(listener, app).await?;
    Ok(())
}

/// Vérifie que l'API tourne et qu'elle parle bien à la base.
async fn health(State(db): State<PgPool>) -> Json<Value> {
    let db_ok = sqlx::query("SELECT 1").execute(&db).await.is_ok();
    Json(json!({ "api": "ok", "db": if db_ok { "ok" } else { "error" } }))
}
