use crate::api_keys::{problem, reply, with_db, KeySpec, SessionUser};
use crate::state::AppState;
use axum::extract::{rejection::JsonRejection, Extension, Path, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{get, put};
use axum::{Json, Router};
use serde_json::json;

type KeyResult = Result<Response, Response>;

fn spec(body: Result<Json<KeySpec>, JsonRejection>) -> Result<KeySpec, Response> {
    body.ok()
        .map(|Json(value)| value)
        .filter(KeySpec::valid)
        .ok_or_else(|| {
            problem(
                StatusCode::BAD_REQUEST,
                "名称须为 1 至 64 个字符，分钟限额为 1–600，每日限额为 1–864000，限额须为整数，enabled 须为布尔值",
            )
        })
}

fn changed(found: bool) -> Response {
    if found {
        reply(StatusCode::OK, json!({"code":200}))
    } else {
        problem(StatusCode::NOT_FOUND, "密钥不存在")
    }
}

async fn list(
    State(state): State<AppState>,
    Extension(SessionUser(owner)): Extension<SessionUser>,
) -> KeyResult {
    let keys = with_db(state.db, move |db| db.list_keys(&owner)).await?;
    Ok(reply(StatusCode::OK, json!({"code":200,"data":keys})))
}

async fn create(
    State(state): State<AppState>,
    Extension(SessionUser(owner)): Extension<SessionUser>,
    body: Result<Json<KeySpec>, JsonRejection>,
) -> KeyResult {
    let value = spec(body)?;
    let key = with_db(state.db, move |db| db.create_key(&owner, value)).await?;
    Ok(reply(StatusCode::CREATED, json!({"code":201,"data":key})))
}

async fn update(
    State(state): State<AppState>,
    Extension(SessionUser(owner)): Extension<SessionUser>,
    Path(id): Path<String>,
    body: Result<Json<KeySpec>, JsonRejection>,
) -> KeyResult {
    let value = spec(body)?;
    Ok(changed(
        with_db(state.db, move |db| db.update_key(&owner, &id, value)).await?,
    ))
}

async fn revoke(
    State(state): State<AppState>,
    Extension(SessionUser(owner)): Extension<SessionUser>,
    Path(id): Path<String>,
) -> KeyResult {
    Ok(changed(
        with_db(state.db, move |db| db.revoke_key(&owner, &id)).await?,
    ))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/keys", get(list).post(create))
        .route("/api/keys/{id}", put(update).delete(revoke))
}
