use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{
    error::AppError,
    models::project::{CreateProject, Project},
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
) -> Result<Json<Vec<Project>>, AppError> {
    let projects = sqlx::query_as::<_, Project>(
        r#"
        SELECT
            id, name, description, status, owner_id,
            start_date, due_date, created_at, updated_at
        FROM projects
        ORDER BY created_at DESC
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(projects))
}

pub async fn find(
    State(state): State<AppState>,
    Path(project_id): Path<Uuid>,
) -> Result<Json<Project>, AppError> {
    let project = sqlx::query_as::<_, Project>(
        r#"
        SELECT
            id, name, description, status, owner_id,
            start_date, due_date, created_at, updated_at
        FROM projects
        WHERE id = $1
        "#,
    )
    .bind(project_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(Json(project))
}

pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<CreateProject>,
) -> Result<(StatusCode, Json<Project>), AppError> {
    if input.name.trim().is_empty() {
        return Err(AppError::Validation(
            "O nome do projeto é obrigatório".to_string(),
        ));
    }

    let project = sqlx::query_as::<_, Project>(
        r#"
        INSERT INTO projects (
            name,
            description,
            owner_id,
            start_date,
            due_date
        )
        VALUES ($1, $2, $3, $4, $5)
        RETURNING
            id, name, description, status, owner_id,
            start_date, due_date, created_at, updated_at
        "#,
    )
    .bind(input.name.trim())
    .bind(input.description)
    .bind(input.owner_id)
    .bind(input.start_date)
    .bind(input.due_date)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(project)))
}