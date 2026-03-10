mod api;
mod domains;
mod repository;
mod service;
mod settings;
mod utils;

use crate::api::router::create_router;
use crate::repository::postgres::create_pool;
use crate::repository::repository::Repository;
use crate::service::service::Service;
use crate::utils::jwt::jwt_manager::JwtManager;
use jsonwebtoken;
use settings::settings::Settings;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    jsonwebtoken::crypto::rust_crypto::DEFAULT_PROVIDER
        .install_default()
        .expect("Failed to install CryptoProvider");

    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();

    let s = Settings::new();
    let pool = create_pool(s.database.clone()).await;
    let repo = Arc::new(Repository::new(pool));
    let jwt_manager = JwtManager::new(s.jwt);
    let service = Service::new(repo.clone(), jwt_manager.clone());
    let router = create_router(service, repo.clone(), jwt_manager.clone());

    let listener =
        tokio::net::TcpListener::bind(format!("localhost:{}", s.server.port.to_string()))
            .await
            .unwrap();
    axum::serve(listener, router.into_make_service())
        .await
        .unwrap()
}
