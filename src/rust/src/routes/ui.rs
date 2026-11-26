use crate::state::AppState;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use tower_http::services::ServeDir;

async fn index(State(state): State<AppState>) -> Response {
    template(&state, "index.html")
}

async fn tools(State(state): State<AppState>) -> Response {
    template(&state, "tools.html")
}

fn template(state: &AppState, filename: &str) -> Response {
    if !state.config.read().system.web_ui {
        return (
            StatusCode::NOT_FOUND,
            axum::Json(serde_json::json!({
                "code": 404,
                "msg": "Web UI 未启用"
            })),
        )
            .into_response();
    }

    let template_path = state.project_root.join("templates").join(filename);
    match std::fs::read_to_string(&template_path) {
        Ok(html) => Html(html).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("无法读取模板: {}", template_path.display()),
        )
            .into_response(),
    }
}

pub fn routes(state: &AppState) -> Router<AppState> {
    let static_dir = state.project_root.join("static");
    let mut router = Router::new().route("/", get(index)).route("/tools", get(tools));

    if static_dir.exists() {
        router = router.nest_service("/static", ServeDir::new(static_dir));
    }

    router
}
