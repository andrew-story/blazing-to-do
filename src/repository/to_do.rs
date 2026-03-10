use crate::domains::to_do::{CreateTodoModel, TodoModel};
use async_trait::async_trait;
use sqlx::PgPool;

#[async_trait]
pub trait TodoRepoTrait: Send + Sync {
    async fn get(&self, todo_id: i64) -> Result<TodoModel, sqlx::Error>;
    async fn all(&self) -> Result<Vec<TodoModel>, sqlx::Error>;
    async fn create(&self, model: CreateTodoModel, user_id: i64) -> Result<TodoModel, sqlx::Error>;
    async fn update(&self, model: CreateTodoModel, todo_id: i64) -> Result<TodoModel, sqlx::Error>;
    async fn delete(&self, todo_id: i64) -> Result<i64, sqlx::Error>;
}
pub struct TodoRepo {
    pool: PgPool,
}

impl TodoRepo {
    pub fn new(pool: PgPool) -> TodoRepo {
        TodoRepo { pool }
    }
}

#[async_trait]
impl TodoRepoTrait for TodoRepo {
    async fn get(&self, todo_id: i64) -> Result<TodoModel, sqlx::Error> {
        sqlx::query_as::<_, TodoModel>("SELECT * FROM todo where id = $1")
            .bind(todo_id)
            .fetch_one(&self.pool)
            .await
    }
    async fn all(&self) -> Result<Vec<TodoModel>, sqlx::Error> {
        sqlx::query_as::<_, TodoModel>("SELECT * FROM todo")
            .fetch_all(&self.pool)
            .await
    }
    async fn create(&self, model: CreateTodoModel, user_id: i64) -> Result<TodoModel, sqlx::Error> {
        sqlx::query_as::<_, TodoModel>(
            "INSERT INTO todo (user_id, title, text) VALUES ($1, $2, $3) RETURNING *",
        )
        .bind(user_id)
        .bind(model.title)
        .bind(model.text)
        .fetch_one(&self.pool)
        .await
    }
    async fn update(&self, model: CreateTodoModel, todo_id: i64) -> Result<TodoModel, sqlx::Error> {
        sqlx::query_as::<_, TodoModel>(
            "UPDATE todo SET title = $1, text = $2, updated_at = now() WHERE id = $3 RETURNING *",
        )
        .bind(model.title)
        .bind(model.text)
        .bind(todo_id)
        .fetch_one(&self.pool)
        .await
    }
    async fn delete(&self, todo_id: i64) -> Result<i64, sqlx::Error> {
        sqlx::query_scalar::<_, i64>("DELETE FROM todo WHERE id = $1 RETURNING id")
            .bind(todo_id)
            .fetch_one(&self.pool)
            .await
    }
}
