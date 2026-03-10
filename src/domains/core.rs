use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

#[derive(FromRow)]
pub struct AuditableModel {
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

impl From<AuditableModel> for AuditableSchema {
    fn from(model: AuditableModel) -> Self {
        Self {
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}

#[derive(ToSchema, Serialize, Deserialize, Clone)]
pub struct AuditableSchema {
    #[schema(value_type = String, example = "2025-01-01T00:00:00")]
    pub created_at: NaiveDateTime,
    #[schema(value_type = String, example = "2025-01-01T00:00:00")]
    pub updated_at: NaiveDateTime,
}
