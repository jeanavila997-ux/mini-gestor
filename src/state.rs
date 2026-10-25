use sqlx::PgPool;
use tokio::sync::broadcast;

use crate::models::message::ChatEvent;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub chat_tx: broadcast::Sender<ChatEvent>,
}

impl AppState {
    pub fn new(db: PgPool) -> Self {
        let (chat_tx, _) = broadcast::channel(500);

        Self { db, chat_tx }
    }
}