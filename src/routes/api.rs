use axum::{
    routing::{get, patch, post},
    Router,
};

use crate::{
    handlers::{chat, dashboard, health, projects, stages},
    routes::websocket,
    state::AppState,
};

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health::health))
        .route("/api/dashboard", get(dashboard::summary))
        .route(
            "/api/projects",
            get(projects::list).post(projects::create),
        )
        .route("/api/projects/{project_id}", get(projects::find))
        .route(
            "/api/projects/{project_id}/stages",
            get(stages::list_by_project),
        )
        .route("/api/stages", post(stages::create))
        .route(
            "/api/stages/{stage_id}/status",
            patch(stages::update_status),
        )
        .route(
            "/api/chat/rooms/{room_id}/messages",
            get(chat::list_messages).post(chat::send_message),
        )
        .route(
            "/ws/chat/{room_id}",
            get(websocket::chat_socket),
        )
        .with_state(state)
}