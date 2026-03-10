use crate::repository::repository::Repository;
use crate::service::to_do::{TodoService, TodoServiceTrait};
use crate::service::user::{UserService, UserServiceTrait};
use crate::utils::jwt::jwt_manager::JwtManager;
use std::sync::Arc;

pub struct Service {
    pub user: Arc<dyn UserServiceTrait + Send + Sync>,
    pub todo: Arc<dyn TodoServiceTrait + Send + Sync>,
}

impl Service {
    pub fn new(repo: Arc<Repository>, jwt: JwtManager) -> Self {
        Self {
            user: Arc::new(UserService::new(repo.users.clone(), jwt)),
            todo: Arc::new(TodoService::new(repo.todo.clone())),
        }
    }
}
