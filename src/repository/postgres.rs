use crate::settings::settings::PostgresConfig;

use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;

pub async fn create_pool(config: PostgresConfig) -> PgPool {
    PgPoolOptions::new()
        .max_connections(config.max_conn as u32)
        .min_connections(config.idle_conn as u32)
        .idle_timeout(Duration::from_secs(config.idle_time as u64))
        .max_lifetime(Duration::from_secs(config.max_idle_time as u64))
        .connect(&config.dsn())
        .await
        .expect("failed connect to postgres")
}
