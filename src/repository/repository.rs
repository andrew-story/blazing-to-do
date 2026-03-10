use crate::repository::to_do::{TodoRepo, TodoRepoTrait};
use crate::repository::users::{UserRepo, UserRepoTrait};
use sqlx::PgPool;
use std::sync::Arc;

pub struct Repository {
    pub users: Arc<dyn UserRepoTrait + Send + Sync>,
    pub todo: Arc<dyn TodoRepoTrait + Send + Sync>,
}

impl Repository {
    pub fn new(pool: PgPool) -> Self {
        Repository {
            users: Arc::new(UserRepo::new(pool.clone())),
            todo: Arc::new(TodoRepo::new(pool.clone())),
        }
    }
}
