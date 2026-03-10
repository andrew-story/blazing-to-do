use crate::settings::toml;
use std::env;

#[derive(Clone)]
pub struct PostgresConfig {
    user: String,
    password: String,
    host: String,
    port: String,
    db_name: String,

    pub max_conn: i32,
    pub idle_conn: i32,
    pub idle_time: i32,
    pub max_idle_time: i32,
}

impl PostgresConfig {
    pub fn dsn(&self) -> String {
        format!(
            "postgresql://{}:{}@{}:{}/{}",
            self.user, self.password, self.host, self.port, self.db_name
        )
    }
}

#[derive(Clone)]
pub struct ServerConfig {
    pub port: i32,
}

#[derive(Clone)]
pub struct JwtConfig {
    pub expiration_time: i64,
    pub secret: String,
}

#[derive(Clone)]
pub struct Settings {
    pub database: PostgresConfig,
    pub server: ServerConfig,
    pub jwt: JwtConfig,
}

impl Settings {
    pub fn new() -> Self {
        dotenvy::dotenv().ok();
        let toml = toml::TomlConfig::new();

        Self {
            database: PostgresConfig {
                user: env::var("DB_USER").unwrap_or("no_user".to_string()),
                password: env::var("DB_PASSWORD").unwrap_or("no_password".to_string()),
                host: env::var("DB_HOST").unwrap_or("localhost".to_string()),
                port: env::var("DB_PORT").unwrap_or("5432".to_string()),
                db_name: env::var("DB_NAME").unwrap_or("test_db".to_string()),

                max_conn: toml.postgres.max_conn,
                idle_conn: toml.postgres.idle_conn,
                idle_time: toml.postgres.idle_time,
                max_idle_time: toml.postgres.max_idle_time,
            },
            server: ServerConfig {
                port: toml.server.port,
            },
            jwt: JwtConfig {
                expiration_time: toml.jwt.expiration_time,
                secret: env::var("JWT_SECRET").unwrap_or("default".to_string()),
            },
        }
    }
}
