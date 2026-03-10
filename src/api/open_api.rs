use crate::domains::to_do::{CreateTodoSchema, TodoSchema};
use crate::domains::user::CreateUserSchema;
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Blazing Rust Todo",
        version = "1.0.0",
        description = "Extremely blazing rust todo app"
    ),
    paths(
        crate::api::handlers::user::handle_sign_in,
        crate::api::handlers::user::handle_sign_up,
        crate::api::handlers::to_do::handle_get_todo,
        crate::api::handlers::to_do::handle_get_todos,
        crate::api::handlers::to_do::handle_create_todo,
        crate::api::handlers::to_do::handle_update_todo,
        crate::api::handlers::to_do::handle_delete_todo,
    ),
    components(
        schemas(
            CreateUserSchema,
            CreateTodoSchema,
            TodoSchema,
        ),
    ),
    tags(
        (name = "auth", description = "Authorization"),
        (name = "todos", description = "Todo methods"),
    )
)]
pub struct ApiDoc;
