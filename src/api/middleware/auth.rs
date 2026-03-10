use crate::api::router::AppState;
use crate::domains::user::UserMapper;
use axum::extract::State;
use axum::{extract::Request, http::StatusCode, middleware::Next, response::Response};
use axum_extra::extract::CookieJar;

pub async fn auth_middleware(
    State(state): State<AppState>,
    cookies: CookieJar,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let token = cookies
        .get("token")
        .and_then(|v| Some(v.value()))
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let data = state.jwt.verify_token(token.to_string());
    let claims = data.map_err(|_| StatusCode::UNAUTHORIZED)?.claims;

    let user = state
        .repo
        .users
        .get_by_id(claims.sub)
        .await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    request
        .extensions_mut()
        .insert(UserMapper::prepare_schema(user));
    Ok(next.run(request).await)
}
