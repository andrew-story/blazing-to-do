use crate::domains::to_do::{CreateTodoSchema, TodoMapper, TodoSchema};
use crate::repository::to_do::TodoRepoTrait;
use async_trait::async_trait;
use std::error::Error;
use std::sync::Arc;

#[async_trait]
pub trait TodoServiceTrait: Send + Sync {
    async fn get(&self, todo_id: i64) -> Result<TodoSchema, Box<dyn Error + Send + Sync>>;
    async fn get_all(&self) -> Result<Vec<TodoSchema>, Box<dyn Error + Send + Sync>>;
    async fn create(
        &self,
        model: CreateTodoSchema,
        user_id: i64,
    ) -> Result<TodoSchema, Box<dyn Error + Send + Sync>>;
    async fn update(
        &self,
        model: CreateTodoSchema,
        todo_id: i64,
    ) -> Result<TodoSchema, Box<dyn Error + Send + Sync>>;
    async fn delete(&self, todo_id: i64) -> Result<i64, Box<dyn Error + Send + Sync>>;
}

pub struct TodoService {
    repo: Arc<dyn TodoRepoTrait + Send + Sync>,
}

impl TodoService {
    pub fn new(repo: Arc<dyn TodoRepoTrait + Send + Sync>) -> Self {
        Self { repo }
    }
}

#[async_trait]
impl TodoServiceTrait for TodoService {
    async fn get(&self, todo_id: i64) -> Result<TodoSchema, Box<dyn Error + Send + Sync>> {
        let post = self.repo.get(todo_id).await?;
        Ok(TodoMapper::prepare_schema(post))
    }
    async fn get_all(&self) -> Result<Vec<TodoSchema>, Box<dyn Error + Send + Sync>> {
        let data = self.repo.all().await?;
        Ok(data
            .into_iter()
            .map(|v| TodoMapper::prepare_schema(v))
            .collect())
    }
    async fn create(
        &self,
        model: CreateTodoSchema,
        user_id: i64,
    ) -> Result<TodoSchema, Box<dyn Error + Send + Sync>> {
        let model = TodoMapper::prepare_model(model);
        let post = self.repo.create(model, user_id).await?;
        Ok(TodoMapper::prepare_schema(post))
    }
    async fn update(
        &self,
        model: CreateTodoSchema,
        todo_id: i64,
    ) -> Result<TodoSchema, Box<dyn Error + Send + Sync>> {
        let model = TodoMapper::prepare_model(model);
        let post = self.repo.update(model, todo_id).await?;
        Ok(TodoMapper::prepare_schema(post))
    }
    async fn delete(&self, todo_id: i64) -> Result<i64, Box<dyn Error + Send + Sync>> {
        let id = self.repo.delete(todo_id).await?;
        Ok(id)
    }
}
