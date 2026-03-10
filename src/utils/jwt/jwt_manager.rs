use crate::domains::user::PublicUserSchema;
use crate::settings::settings::JwtConfig;
use bcrypt::{BcryptError, BcryptResult, DEFAULT_COST, hash, verify};
use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, TokenData, Validation, decode, encode,
};
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: i64,
    pub user: String,
    pub exp: i64,
}

#[derive(Clone)]
pub struct JwtManager {
    secret: String,
    expiration_time: i64,
}

impl JwtManager {
    pub fn new(conf: JwtConfig) -> Self {
        Self {
            secret: conf.secret,
            expiration_time: conf.expiration_time,
        }
    }

    pub fn create_token(&self, data: PublicUserSchema) -> String {
        let exp = chrono::Utc::now() + Duration::from_secs(self.expiration_time as u64);
        let claims = Claims {
            sub: data.id,
            user: data.username,
            exp: exp.timestamp(),
        };
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.secret.as_bytes()),
        )
        .unwrap()
    }

    pub fn verify_token(
        &self,
        token: String,
    ) -> Result<TokenData<Claims>, jsonwebtoken::errors::Error> {
        decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.secret.as_bytes()),
            &Validation::new(Algorithm::HS256),
        )
    }

    pub fn hash_pwd(&self, pwd: String) -> Result<String, BcryptError> {
        hash(pwd, DEFAULT_COST)
    }

    pub fn verify_pwd(&self, pwd: String, hashed_pwd: &str) -> BcryptResult<bool> {
        verify(pwd, hashed_pwd)
    }
}
