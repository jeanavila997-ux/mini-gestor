use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{
    error::AppError,
    models::message::{ChatEvent, CreateMessage, Message},
    state::AppState,
};

pub async fn list_messages(
    State(state): State<AppState>,
    Path(room_id): Path<Uuid>,
) -> Result<Json<Vec<Message>>, AppError> {
    let messages = sqlx::query_as::<_, Message>(
        r#"
        SELECT
            id, room_id, sender_id, reply_to_id,
            content, message_type, created_at, edited_at
        FROM messages
        WHERE room_id = $1
        ORDER BY created_at ASC
        LIMIT 200
        "#,
    )
    .bind(room_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(messages))
}

pub async fn send_message(
    State(state): State<AppState>,
    Path(room_id): Path<Uuid>,
    Json(input): Json<CreateMessage>,
) -> Result<(StatusCode, Json<Message>), AppError> {
    if input.content.trim().is_empty() {
        return Err(AppError::Validation(
            "A mensagem não pode ficar vazia".to_string(),
        ));
    }

    let message = sqlx::query_as::<_, Message>(
        r#"
        INSERT INTO messages (
            room_id,
            sender_id,
            reply_to_id,
            content
        )
        VALUES ($1, $2, $3, $4)
        RETURNING
            id, room_id, sender_id, reply_to_id,
            content, message_type, created_at, edited_at
        "#,
    )
    .bind(room_id)
    .bind(input.sender_id)
    .bind(input.reply_to_id)
    .bind(input.content.trim())
    .fetch_one(&state.db)
    .await?;

    let event = ChatEvent {
        room_id,
        message: message.clone(),
    };

    let _ = state.chat_tx.send(event);

    Ok((StatusCode::CREATED, Json(message)))
}