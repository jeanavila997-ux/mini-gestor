mod config;
mod error;
mod handlers;
mod models;
mod routes;
mod state;

use std::time::Duration;

use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing_subscriber::EnvFilter;

use crate::{
    config::Config,
    routes::api::create_router,
    state::AppState,
};

#[tokio::main]
async fn main() {
    let config = Config::from_env();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("mini_gestor=debug")),
        )
        .init();

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&config.database_url)
        .await
        .expect("Não foi possível conectar ao PostgreSQL");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Não foi possível executar as migrations");

    let state = AppState::new(pool);

    let app = create_router(state)
        .layer(TraceLayer::new_for_http())
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        );

    let address = config.address();

    let listener = TcpListener::bind(&address)
        .await
        .expect("Não foi possível abrir a porta da aplicação");

    tracing::info!("Servidor iniciado em http://{}", address);

    axum::serve(listener, app)
        .await
        .expect("Erro ao executar o servidor");
}