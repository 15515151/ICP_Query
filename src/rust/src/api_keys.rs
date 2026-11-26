use crate::database::{Database, SharedDb};
use anyhow::Result;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use rand::{rngs::OsRng, RngCore};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use uuid::Uuid;

#[derive(Clone)]
pub struct SessionUser(pub String);

#[derive(Clone)]
pub struct KeyQuery;

#[derive(Deserialize)]
pub struct KeySpec {
    name: String,
    rpm: i64,
    #[serde(default, deserialize_with = "read_optional")]
    daily_limit: Option<i64>,
    #[serde(default, deserialize_with = "read_optional")]
    enabled: Option<bool>,
}

fn read_optional<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(input: D) -> Result<Option<T>, D::Error> {
    T::deserialize(input).map(Some)
}

const DAY_SECONDS: i64 = 86_400;

fn day_start(now: i64) -> i64 {
    now - (now + 8 * 3600).rem_euclid(DAY_SECONDS)
}

pub fn init_key_store(conn: &mut Connection) -> Result<()> {
    conn.execute_batch(include_str!("../../python/api_keys.sql"))?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let migrated: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('api_keys') WHERE name='daily_limit')",
        [],
        |row| row.get(0),
    )?;
    if !migrated {
        tx.execute_batch(include_str!("../../python/api_keys_daily.sql"))?;
    }
    tx.commit()?;
    Ok(())
}

impl KeySpec {
    pub fn valid(&self) -> bool {
        (1..=64).contains(&self.name.trim().chars().count())
            && (1..=600).contains(&self.rpm)
            && self
                .daily_limit
                .is_none_or(|limit| (1..=864000).contains(&limit))
    }
}

struct Window {
    remaining: i64,
    limit: i64,
    reset: i64,
}

pub struct Quota {
    minute: Window,
    day: Window,
    pub retry: Option<i64>,
}

impl Quota {
    pub fn blocked_message(&self) -> &'static str {
        if self.day.remaining == 0 {
            "今日限额已用尽"
        } else {
            "本分钟限额已用尽"
        }
    }

    pub fn set_headers(&self, headers: &mut HeaderMap) {
        for (name, value) in [
            ("x-ratelimit-remaining", self.minute.remaining),
            ("x-ratelimit-limit", self.minute.limit),
            ("x-ratelimit-reset", self.minute.reset),
            ("x-ratelimit-daily-remaining", self.day.remaining),
            ("x-ratelimit-daily-limit", self.day.limit),
            ("x-ratelimit-daily-reset", self.day.reset),
        ] {
            headers.insert(name, value.into());
        }
        if let Some(seconds) = self.retry {
            headers.insert(header::RETRY_AFTER, seconds.into());
        }
        headers.insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
    }
}

impl Database {
    pub fn list_keys(&self, owner: &str) -> Result<Vec<Value>> {
        let conn = self.connect()?;
        let today = day_start(chrono::Utc::now().timestamp());
        let mut stmt = conn.prepare("SELECT id,name,prefix,rpm,enabled,created_at,last_used_at,requests,daily_limit,
            CASE WHEN day_start=? THEN day_count ELSE 0 END FROM api_keys WHERE owner=? ORDER BY created_at DESC,rowid DESC")?;
        let rows = stmt.query_map(params![today, owner], |row| {
            let daily_limit: i64 = row.get(8)?;
            let daily_used: i64 = row.get(9)?;
            Ok(json!({
                "id": row.get::<_, String>(0)?, "name": row.get::<_, String>(1)?,
                "prefix": row.get::<_, String>(2)?, "rpm": row.get::<_, i64>(3)?,
                "enabled": row.get::<_, bool>(4)?, "created_at": row.get::<_, i64>(5)?,
                "last_used_at": row.get::<_, Option<i64>>(6)?, "requests": row.get::<_, i64>(7)?,
                "daily_limit": daily_limit, "daily_used": daily_used, "daily_remaining": (daily_limit-daily_used).max(0), "daily_reset": today+DAY_SECONDS
            }))
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn create_key(&self, owner: &str, spec: KeySpec) -> Result<Value> {
        let mut bytes = [0u8; 32];
        OsRng.try_fill_bytes(&mut bytes)?;
        let token = format!("icp_{}", hex::encode(bytes));
        let id = Uuid::new_v4().simple().to_string();
        let digest = hex::encode(Sha256::digest(token.as_bytes()));
        self.connect()?.execute("INSERT INTO api_keys (id,owner,digest,prefix,name,rpm,daily_limit,enabled,created_at) VALUES (?,?,?,?,?,?,?,?,?)",
            params![id, owner, digest, &token[..12], spec.name.trim(), spec.rpm, spec.daily_limit.unwrap_or(1000), spec.enabled.unwrap_or(true), chrono::Utc::now().timestamp()])?;
        Ok(json!({"id": id, "key": token}))
    }

    pub fn update_key(&self, owner: &str, id: &str, spec: KeySpec) -> Result<bool> {
        Ok(self.connect()?.execute(
            "UPDATE api_keys SET name=?,rpm=?,daily_limit=COALESCE(?,daily_limit),enabled=COALESCE(?,enabled) WHERE owner=? AND id=?",
            params![spec.name.trim(), spec.rpm, spec.daily_limit, spec.enabled, owner, id],
        )? == 1)
    }

    pub fn revoke_key(&self, owner: &str, id: &str) -> Result<bool> {
        Ok(self
            .connect()?
            .execute("DELETE FROM api_keys WHERE owner=? AND id=?", [owner, id])?
            == 1)
    }

    pub fn consume_key(&self, token: &str, owners: &[String]) -> Result<Option<Quota>> {
        let digest = hex::encode(Sha256::digest(token.as_bytes()));
        let mut conn = self.connect()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let now = chrono::Utc::now().timestamp();
        let start = now - now % 60;
        let today = day_start(now);
        let record = tx.query_row("SELECT id, owner, rpm, CASE WHEN window_start=? THEN window_count ELSE 0 END,
            daily_limit, CASE WHEN day_start=? THEN day_count ELSE 0 END FROM api_keys WHERE digest=? AND enabled=1",
            params![start, today, digest], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?, row.get::<_, i64>(4)?, row.get::<_, i64>(5)?))).optional()?;
        let Some((id, owner, limit, used, daily_limit, daily_used)) = record else {
            return Ok(None);
        };
        if !owners.contains(&owner) {
            return Ok(None);
        }
        let mut minute = Window {
            limit,
            remaining: (limit - used).max(0),
            reset: start + 60,
        };
        let mut day = Window {
            limit: daily_limit,
            remaining: (daily_limit - daily_used).max(0),
            reset: today + DAY_SECONDS,
        };
        if minute.remaining == 0 || day.remaining == 0 {
            let wait = if day.remaining == 0 {
                day.reset
            } else {
                minute.reset
            } - now;
            return Ok(Some(Quota {
                minute,
                day,
                retry: Some(wait),
            }));
        }
        tx.execute("UPDATE api_keys SET window_start=?,window_count=?,day_start=?,day_count=?,requests=requests+1,last_used_at=? WHERE id=?",
            params![start, used + 1, today, daily_used + 1, now, id])?;
        tx.commit()?;
        minute.remaining -= 1;
        day.remaining -= 1;
        Ok(Some(Quota {
            minute,
            day,
            retry: None,
        }))
    }
}

pub fn reply(status: StatusCode, body: Value) -> Response {
    (status, [(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

pub fn problem(status: StatusCode, message: &str) -> Response {
    reply(status, json!({"code":status.as_u16(), "message":message}))
}

pub async fn with_db<T: Send + 'static>(
    db: SharedDb,
    work: impl FnOnce(&Database) -> Result<T> + Send + 'static,
) -> Result<T, Response> {
    tokio::task::spawn_blocking(move || work(&db))
        .await
        .map_err(anyhow::Error::from)
        .and_then(|out| out)
        .map_err(|err| {
            tracing::error!("密钥存储不可用: {err}");
            problem(StatusCode::SERVICE_UNAVAILABLE, "密钥服务暂不可用")
        })
}
