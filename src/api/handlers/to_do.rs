use crate::api::router::AppState;
use crate::domains::to_do::{CreateTodoSchema, TodoSchema};
use crate::domains::user::PublicUserSchema;
use axum::Extension;
use axum::extract::{Path, State};
use axum::http::{StatusCode};
use axum::response::IntoResponse;
use axum::{Json, Router, routing::get};

pub fn todo_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(handle_get_todos).post(handle_create_todo))
        .route(
            "/{id}",
            get(handle_get_todo)
                .put(handle_update_todo)
                .delete(handle_delete_todo),
        )
}

#[utoipa::path(
    get,
    path = "/api/todo/{id}",
    tag = "todos",
    params(
        ("id" = i64, Path, description = "todo id for update")
    ),
    responses(
        (status = 200, body = TodoSchema),
        (status = 404, description = "Not Found"),
        (status = 500, description = "Internal Server Error")
    )
)]
pub async fn handle_get_todo(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    let data = state.service.todo.get(id).await;
    match data {
        Ok(post) => (StatusCode::OK, Json::from(post)).into_response(),
        Err(e) => (StatusCode::NOT_FOUND, e.to_string()).into_response(),
    }
}

#[utoipa::path(
    get,
    path = "/api/todo",
    tag = "todos",
    responses(
        (status = 200, body = Vec<TodoSchema>),
        (status = 500, description = "Internal Server Error")
    )
)]
pub async fn handle_get_todos(State(state): State<AppState>) -> impl IntoResponse {
    let data = state.service.todo.get_all().await;
    match data {
        Ok(posts) => (StatusCode::OK, Json::from(posts)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[utoipa::path(
    post,
    path = "/api/todo",
    tag = "todos",
    request_body = CreateTodoSchema,
    responses(
        (status = 201, body = TodoSchema),
        (status = 500, description = "Internal Server Error")
    )
)]
pub async fn handle_create_todo(
    State(state): State<AppState>,
    Extension(user): Extension<PublicUserSchema>,
    Json(payload): Json<CreateTodoSchema>,
) -> impl IntoResponse {
    let data = state.service.todo.create(payload, user.id).await;
    match data {
        Ok(posts) => (StatusCode::OK, Json::from(posts)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[utoipa::path(
    put,
    path = "/api/todo/{id}",
    tag = "todos",
    params(
        ("id" = i64, Path, description = "todo id for update")
    ),
    request_body = CreateTodoSchema,
    responses(
        (status = 200, body = TodoSchema),
        (status = 404, description = "Not Found"),
        (status = 500, description = "Internal Server Error")
    )
)]
pub async fn handle_update_todo(
    State(state): State<AppState>,
    Extension(user): Extension<PublicUserSchema>,
    Path(id): Path<i64>,
    Json(payload): Json<CreateTodoSchema>,
) -> impl IntoResponse {
    //TODO implement todo owner validation before update
    let data = state.service.todo.update(payload, id).await;
    match data {
        Ok(posts) => (StatusCode::OK, Json::from(posts)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[utoipa::path(
    delete,
    path = "/api/todo/{id}",
    tag = "todos",
    params(
        ("id" = i64, Path, description = "todo id for delete")
    ),
    responses(
        (status = 200),
        (status = 404, description = "Not Found"),
        (status = 500, description = "Internal Server Error")
    )
)]
pub async fn handle_delete_todo(
    State(state): State<AppState>,
    Extension(user): Extension<PublicUserSchema>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    //TODO implement todo owner validation before delete
    let del_id = state.service.todo.delete(id).await;
    match del_id {
        Ok(del_id) => (StatusCode::OK, del_id.to_string()).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}
