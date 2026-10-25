use axum::{extract::State, Json};

use crate::{
    error::AppError,
    models::dashboard::DashboardSummary,
    state::AppState,
};

pub async fn summary(
    State(state): State<AppState>,
) -> Result<Json<DashboardSummary>, AppError> {
    let total_projects: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM projects")
            .fetch_one(&state.db)
            .await?;

    let active_projects: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM projects WHERE status = 'active'",
    )
    .fetch_one(&state.db)
    .await?;

    let pending_stages: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM stages WHERE status = 'pending'",
    )
    .fetch_one(&state.db)
    .await?;

    let overdue_stages: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM stages
        WHERE due_date < CURRENT_DATE
          AND status <> 'completed'
        "#,
    )
    .fetch_one(&state.db)
    .await?;

    let completed_stages: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM stages WHERE status = 'completed'",
    )
    .fetch_one(&state.db)
    .await?;

    Ok(Json(DashboardSummary {
        total_projects,
        active_projects,
        pending_stages,
        overdue_stages,
        completed_stages,
    }))
}