use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct DashboardSummary {
    pub total_projects: i64,
    pub active_projects: i64,
    pub pending_stages: i64,
    pub overdue_stages: i64,
    pub completed_stages: i64,
}