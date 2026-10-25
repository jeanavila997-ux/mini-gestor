use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use uuid::Uuid;

use crate::{
    error::AppError,
    models::stage::{CreateStage, Stage, UpdateStageStatus},
    state::AppState,
};

pub async fn list_by_project(
    State(state): State<AppState>,
    Path(project_id): Path<Uuid>,
) -> Result<Json<Vec<Stage>>, AppError> {
    let stages = sqlx::query_as::<_, Stage>(
        r#"
        SELECT
            id, project_id, title, description, status, priority,
            responsible_id, role_id, dependency_id, progress,
            start_date, due_date, created_at, completed_at
        FROM stages
        WHERE project_id = $1
        ORDER BY created_at ASC
        "#,
    )
    .bind(project_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(stages))
}

pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<CreateStage>,
) -> Result<(StatusCode, Json<Stage>), AppError> {
    if input.title.trim().is_empty() {
        return Err(AppError::Validation(
            "O título da etapa é obrigatório".to_string(),
        ));
    }

    let priority = input.priority.unwrap_or_else(|| "normal".to_string());

    let stage = sqlx::query_as::<_, Stage>(
        r#"
        INSERT INTO stages (
            project_id,
            title,
            description,
            priority,
            responsible_id,
            role_id,
            dependency_id,
            start_date,
            due_date
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        RETURNING
            id, project_id, title, description, status, priority,
            responsible_id, role_id, dependency_id, progress,
            start_date, due_date, created_at, completed_at
        "#,
    )
    .bind(input.project_id)
    .bind(input.title.trim())
    .bind(input.description)
    .bind(priority)
    .bind(input.responsible_id)
    .bind(input.role_id)
    .bind(input.dependency_id)
    .bind(input.start_date)
    .bind(input.due_date)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(stage)))
}

pub async fn update_status(
    State(state): State<AppState>,
    Path(stage_id): Path<Uuid>,
    Json(input): Json<UpdateStageStatus>,
) -> Result<Json<Stage>, AppError> {
    if !(0..=100).contains(&input.progress) {
        return Err(AppError::Validation(
            "O progresso precisa estar entre 0 e 100".to_string(),
        ));
    }

    let completed_at = if input.status == "completed" {
        Some(Utc::now())
    } else {
        None
    };

    let stage = sqlx::query_as::<_, Stage>(
        r#"
        UPDATE stages
        SET
            status = $1,
            progress = $2,
            completed_at = $3
        WHERE id = $4
        RETURNING
            id, project_id, title, description, status, priority,
            responsible_id, role_id, dependency_id, progress,
            start_date, due_date, created_at, completed_at
        "#,
    )
    .bind(input.status)
    .bind(input.progress)
    .bind(completed_at)
    .bind(stage_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(Json(stage))
}