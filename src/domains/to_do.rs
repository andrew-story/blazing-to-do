use crate::domains::core::{AuditableModel, AuditableSchema};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

#[derive(FromRow)]
pub struct TodoModel {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub text: String,
    #[sqlx(flatten)]
    pub dates: AuditableModel,
}

#[derive(FromRow)]
pub struct CreateTodoModel {
    pub title: String,
    pub text: String,
}

#[derive(ToSchema, Serialize, Deserialize)]
pub struct TodoSchema {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub text: String,
    #[serde(flatten)]
    pub dates: AuditableSchema,
}

#[derive(ToSchema, Serialize, Deserialize)]
pub struct CreateTodoSchema {
    pub title: String,
    pub text: String,
}

pub struct TodoMapper {}

impl TodoMapper {
    pub fn prepare_schema(model: TodoModel) -> TodoSchema {
        TodoSchema {
            id: model.id,
            user_id: model.user_id,
            title: model.title,
            text: model.text,
            dates: AuditableSchema::from(model.dates),
        }
    }

    pub fn prepare_model(model: CreateTodoSchema) -> CreateTodoModel {
        CreateTodoModel {
            title: model.title,
            text: model.text,
        }
    }
}
