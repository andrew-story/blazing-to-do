use crate::domains::core::{AuditableModel, AuditableSchema};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

#[derive(FromRow)]
pub struct UserModel {
    pub id: i64,
    pub username: String,
    pub password: String,
    #[sqlx(flatten)]
    pub dates: AuditableModel,
}

#[derive(FromRow)]
pub struct CreateUserModel {
    pub username: String,
    pub password: String,
}

#[derive(ToSchema, Deserialize, Serialize)]
pub struct CreateUserSchema {
    pub username: String,
    pub password: String,
}

#[derive(ToSchema, Deserialize, Serialize, Clone)]
pub struct PublicUserSchema {
    pub id: i64,
    pub username: String,
    pub dates: AuditableSchema,
}

pub struct UserMapper {}

impl UserMapper {
    pub fn prepare_schema(model: UserModel) -> PublicUserSchema {
        PublicUserSchema {
            id: model.id,
            username: model.username,
            dates: AuditableSchema::from(model.dates),
        }
    }

    pub fn prepare_model(model: CreateUserSchema) -> CreateUserModel {
        CreateUserModel {
            username: model.username,
            password: model.password,
        }
    }
}
