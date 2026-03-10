use crate::api::handlers::to_do::todo_routes;
use crate::api::handlers::user::users_routes;
use crate::api::middleware::auth::auth_middleware;
use crate::api::open_api::ApiDoc;
use crate::repository::repository::Repository;
use crate::service::service::Service;
use crate::utils::jwt::jwt_manager::JwtManager;
use axum::Router;
use axum::middleware;
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(Clone)]
pub struct AppState {
    pub service: Arc<Service>,
    pub repo: Arc<Repository>,
    pub jwt: JwtManager,
}
pub fn create_state(service: Service, repo: Arc<Repository>, jwt: JwtManager) -> AppState {
    AppState {
        service: Arc::new(service),
        repo,
        jwt,
    }
}

pub fn create_router(service: Service, repo: Arc<Repository>, jwt_manager: JwtManager) -> Router {
    let state = create_state(service, repo, jwt_manager);
    let need_auth =
        Router::new()
            .nest("/todo", todo_routes())
            .layer(middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            ));

    let public = Router::new().nest("/users", users_routes());

    Router::new()
        .nest("/api", need_auth.merge(public))
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
