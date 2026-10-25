use axum::{
    extract::{
        ws::{Message as WsMessage, WebSocket, WebSocketUpgrade},
        Path, State,
    },
    response::Response,
};
use futures_util::{SinkExt, StreamExt};
use uuid::Uuid;

use crate::state::AppState;

pub async fn chat_socket(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Path(room_id): Path<Uuid>,
) -> Response {
    ws.on_upgrade(move |socket| handle_socket(socket, state, room_id))
}

async fn handle_socket(
    socket: WebSocket,
    state: AppState,
    room_id: Uuid,
) {
    let (mut sender, mut receiver) = socket.split();
    let mut chat_rx = state.chat_tx.subscribe();

    let send_task = tokio::spawn(async move {
        while let Ok(event) = chat_rx.recv().await {
            if event.room_id != room_id {
                continue;
            }

            let Ok(payload) = serde_json::to_string(&event) else {
                continue;
            };

            if sender.send(WsMessage::Text(payload.into())).await.is_err() {
                break;
            }
        }
    });

    let receive_task = tokio::spawn(async move {
        while let Some(Ok(message)) = receiver.next().await {
            if matches!(message, WsMessage::Close(_)) {
                break;
            }
        }
    });

    tokio::select! {
        _ = send_task => {},
        _ = receive_task => {},
    }
}