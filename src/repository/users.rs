use crate::domains::user::{CreateUserModel, UserModel};
use async_trait::async_trait;
use sqlx::PgPool;

#[async_trait]
pub trait UserRepoTrait: Send + Sync {
    async fn get_by_id(&self, todo_id: i64) -> Result<UserModel, sqlx::Error>;
    async fn get_by_username(&self, username: String) -> Result<UserModel, sqlx::Error>;
    async fn create(&self, model: CreateUserModel) -> Result<UserModel, sqlx::Error>;
}

pub struct UserRepo {
    pool: PgPool,
}
impl UserRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepoTrait for UserRepo {
    async fn get_by_id(&self, todo_id: i64) -> Result<UserModel, sqlx::Error> {
        sqlx::query_as::<_, UserModel>("SELECT * FROM app_user where id = $1")
            .bind(todo_id)
            .fetch_one(&self.pool)
            .await
    }
    async fn get_by_username(&self, username: String) -> Result<UserModel, sqlx::Error> {
        sqlx::query_as::<_, UserModel>("SELECT * FROM app_user where username = $1")
            .bind(username)
            .fetch_one(&self.pool)
            .await
    }
    async fn create(&self, model: CreateUserModel) -> Result<UserModel, sqlx::Error> {
        sqlx::query_as::<_, UserModel>(
            "INSERT INTO app_user (username, password) VALUES ($1, $2) RETURNING *",
        )
        .bind(model.username)
        .bind(model.password)
        .fetch_one(&self.pool)
        .await
    }
}
