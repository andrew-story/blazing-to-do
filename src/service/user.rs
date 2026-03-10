use crate::domains::user::{CreateUserSchema, PublicUserSchema, UserMapper};
use crate::repository::users::UserRepoTrait;
use crate::utils::jwt::jwt_manager::JwtManager;
use async_trait::async_trait;
use std::error::Error;
use std::sync::Arc;

#[async_trait]
pub trait UserServiceTrait: Send + Sync {
    async fn sign_in(&self, data: CreateUserSchema)
    -> Result<String, Box<dyn Error + Sync + Send>>;
    async fn sign_up(
        &self,
        data: CreateUserSchema,
    ) -> Result<PublicUserSchema, Box<dyn Error + Sync + Send>>;
}

pub struct UserService {
    repo: Arc<dyn UserRepoTrait + Send + Sync>,
    jwt: JwtManager,
}

impl UserService {
    pub fn new(repo: Arc<dyn UserRepoTrait + Send + Sync>, jwt: JwtManager) -> Self {
        Self { repo, jwt }
    }
}

#[async_trait]
impl UserServiceTrait for UserService {
    async fn sign_in(
        &self,
        data: CreateUserSchema,
    ) -> Result<String, Box<dyn Error + Sync + Send>> {
        let user = self.repo.get_by_username(data.username).await?;
        let is_valid = self.jwt.verify_pwd(data.password, &user.password)?;
        if !is_valid {
            return Err("Invalid login or password".into());
        };
        Ok(self.jwt.create_token(UserMapper::prepare_schema(user)))
    }
    async fn sign_up(
        &self,
        mut data: CreateUserSchema,
    ) -> Result<PublicUserSchema, Box<dyn Error + Sync + Send>> {
        let hashed_pwd = self.jwt.hash_pwd(data.password)?;
        data.password = hashed_pwd;
        let user = self.repo.create(UserMapper::prepare_model(data)).await?;
        Ok(UserMapper::prepare_schema(user))
    }
}
