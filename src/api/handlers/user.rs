use crate::api::router::AppState;
use crate::domains::user::CreateUserSchema;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Json, Router, routing::post};
use axum_extra::extract::cookie::{Cookie, CookieJar};

pub fn users_routes() -> Router<AppState> {
    Router::new()
        .route("/sign-in", post(handle_sign_in))
        .route("/sign-up", post(handle_sign_up))
}

#[utoipa::path(
    post,
    path = "/api/users/sign-in",
    tag = "auth",
    request_body = CreateUserSchema,
    responses(
        (status = 200),
        (status = 400, description = "Invalid login or password")
    )
)]
pub async fn handle_sign_in(
    State(state): State<AppState>,
    cookies: CookieJar,
    Json(payload): Json<CreateUserSchema>,
) -> impl IntoResponse {
    let data = state.service.user.sign_in(payload).await;
    match data {
        Ok(token) => {
            let cookie = Cookie::build(("token", token))
                .http_only(true)
                .secure(false)
                .path("/");
            (StatusCode::OK, cookies.add(cookie)).into_response()
        }
        Err(e) => (StatusCode::FORBIDDEN, e.to_string()).into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/api/users/sign-up",
    tag = "auth",
    request_body = CreateUserSchema,
    responses(
        (status = 201),
        (status = 500, description = "Internal Server Error")
    )
)]
pub async fn handle_sign_up(
    State(state): State<AppState>,
    Json(payload): Json<CreateUserSchema>,
) -> impl IntoResponse {
    let data = state.service.user.sign_up(payload).await;
    match data {
        Ok(_) => StatusCode::OK.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}
