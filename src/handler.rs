use serde::Deserialize;
use serde_json::Value as JsonValue;
use std::pin::Pin;
use std::{future::Future, sync::Arc};
use uuid::Uuid;
use worker::D1Database;
use worker::{wasm_bindgen::JsValue, Request, Response, Result, RouteContext, Router};

use crate::schema::User;
use crate::{page_error, AppState};

const TABLES: &[&str] = &[
    "account_user",
    "account_session",
    "bible_book",
    "bible_chapter",
    "bible_verse",
    "bible_definition",
    "bible_person",
    "bible_note",
    "media_library",
    "media_search",
    "password_entry",
    "storage_dir",
    "storage_file",
    "storage_rev",
    "workout_exercise",
];

fn validate_table_name(table: &str) -> bool {
    TABLES.contains(&table)
}

#[derive(Debug, Deserialize)]
struct CreatePayload {
    title: String,
    completed: Option<bool>,
    id_other: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
struct UpdatePayload {
    title: Option<String>,
    completed: Option<bool>,
    id_other: Option<Uuid>,
}

pub fn get_cookie(req: &Request, name: &str) -> Option<String> {
    req.headers().get("Cookie").ok().flatten().and_then(|cookie_header| {
        cookie_header.split(';').find_map(|pair| {
            let trimmed = pair.trim();
            let (k, v) = trimmed.split_once('=')?;
            if k.trim() == name {
                Some(v.trim().to_string())
            } else {
                None
            }
        })
    })
}

pub async fn current_user(req: &Request, db: &worker::D1Database) -> Result<User> {
    let Some(session_id) = get_cookie(req, "id_session") else {
        return Ok(User::default());
    };
    let sql = "SELECT users.* FROM sessions JOIN users ON sessions.user_id = users.id WHERE sessions.id = ? LIMIT 1";
    let params = [JsValue::from_str(&session_id)];
    let user: Option<User> = db.prepare(sql).bind(&params)?.first(None).await?;
    Ok(user.unwrap_or_default())
}

pub fn get_query_param(req: &Request, key: &str) -> Result<Option<String>> {
    let url = req.url()?;
    Ok(url.query_pairs().find(|(k, _)| k == key).map(|(_, v)| v.into_owned()))
}

pub fn resolve_owner_id(user: &User, id_other: Option<Uuid>, scope_self: &str, scope_other: &str, path: String) -> Result<Uuid, Response> {
    if let Some(other_id) = id_other {
        if !user.has_scope(scope_other) {
            return Err(page_error(path, 403, "Forbidden: missing scope_other").unwrap());
        }
        Ok(other_id)
    } else {
        if !user.has_scope(scope_self) {
            return Err(page_error(path, 403, "Forbidden: missing scope_self").unwrap());
        }
        Ok(user.id().clone())
    }
}

pub type HandlerFn<D> = Box<dyn Fn(Request, RouteContext<D>) -> Pin<Box<dyn Future<Output = Result<Response>> + 'static>>>;

pub async fn load_db_user<D>(req: &Request, ctx: &RouteContext<D>) -> Result<(String, D1Database, User), Response> {
    // URL
    let Ok(url) = req.url() else {
        return Err(Response::error("Error parsing url.", 500).unwrap());
    };
    let path = url.path().to_string();

    // DB
    let Ok(db) = ctx.d1("DB") else {
        return Err(page_error(path.clone(), 500, "Internal Server Error").unwrap());
    };

    // User
    let Ok(user) = current_user(req, &db).await else {
        return Err(page_error(path, 500, "Internal Server Error").unwrap());
    };

    Ok((path, db, user))
}

pub fn with_scope<F>(scope: impl Into<String>, route: F) -> HandlerFn<AppState>
where
    F: Fn(Request, RouteContext<AppState>) -> Result<Response> + 'static,
{
    with_scope_async(scope, move |req, ctx| {
        let result = route(req, ctx);
        Box::pin(async move { result })
    })
}

pub fn with_scope_async<F>(scope: impl Into<String>, route: F) -> HandlerFn<AppState>
where
    F: Fn(Request, RouteContext<AppState>) -> Pin<Box<dyn Future<Output = Result<Response>> + 'static>> + 'static,
{
    let scope = scope.into();
    let route = Arc::new(route);

    Box::new(move |req, mut ctx| {
        let scope = scope.clone();
        let route = Arc::clone(&route);

        Box::pin(async move {
            let (path, db, user) = match load_db_user(&req, &ctx).await {
                Ok((path, db, user)) => (path, db, user),
                Err(res) => return Ok(res),
            };

            if !user.has_scope(&scope) {
                return page_error(path, 401, "Unauthorized: invalid scope");
            }

            ctx.data.db = Some(db);
            ctx.data.user = Some(user);
            route(req, ctx).await
        })
    })
}

pub fn on<D: 'static>(table: impl Into<String>, scope: impl Into<String>) -> HandlerFn<D> {
    let table = table.into();
    let scope = scope.into();
    Box::new(move |req, ctx| {
        let table = table.clone();
        let scope = scope.clone();

        Box::pin(async move {
            Router::new()
                .get_async("/", list(table.clone(), format!("{}/list", scope)))
                .post_async("/", create(table.clone(), format!("{}/create", scope)))
                .get_async("/:id", read(table.clone(), format!("{}/read", scope)))
                .put_async("/:id", update(table.clone(), format!("{}/update", scope)))
                .delete_async("/:id", delete(table, format!("{}/delete", scope)))
                .run(req, ctx.env)
                .await
        })
    })
}

pub fn list<D: 'static>(table: impl Into<String>, scope: impl Into<String>) -> HandlerFn<D> {
    // Convert to string
    let table = table.into();
    let scope = scope.into();
    Box::new(move |req, ctx| {
        // Duplicate or move strings inside
        let table = table.clone();
        let scope = scope.clone();
        let scope_self = format!("{}/self", scope);
        let scope_other = format!("{}/other", scope);

        Box::pin(async move {
            let (path, db, user) = match load_db_user(&req, &ctx).await {
                Ok((path, db, user)) => (path, db, user),
                Err(res) => return Ok(res),
            };
            if !validate_table_name(&table) {
                return page_error(path, 404, "Bad Request: invalid table name.");
            }
            let id_other_param = get_query_param(&req, "id_other")?;
            let owner_id = match resolve_owner_id(
                &user,
                id_other_param.map(|f| Uuid::parse_str(&f).ok()).flatten(),
                &scope_self,
                &scope_other,
                path,
            ) {
                Ok(id) => id,
                Err(resp) => return Ok(resp),
            };

            let sql = format!("SELECT * FROM {table} WHERE user_id = ?");
            let params = [JsValue::from_str(&owner_id.to_string())];
            let rows: Vec<JsonValue> = db.prepare(&sql).bind(&params)?.all().await?.results()?;

            Response::from_json(&rows)
        })
    })
}

pub fn create<D: 'static>(table: impl Into<String>, scope: impl Into<String>) -> HandlerFn<D> {
    // Convert to string
    let table = table.into();
    let scope = scope.into();
    Box::new(move |mut req, ctx| {
        let table = table.clone();
        let scope = scope.clone();
        let scope_self = format!("{}/self", scope);
        let scope_other = format!("{}/other", scope);

        Box::pin(async move {
            let (path, db, user) = match load_db_user(&req, &ctx).await {
                Ok((path, db, user)) => (path, db, user),
                Err(res) => return Ok(res),
            };
            if !validate_table_name(&table) {
                return page_error(path, 404, "Bad Request: invalid table name.");
            }
            let payload: CreatePayload = req.json().await?;

            let owner_id = match resolve_owner_id(&user, payload.id_other, &scope_self, &scope_other, path) {
                Ok(id) => id,
                Err(resp) => return Ok(resp),
            };

            let row_id = Uuid::new_v4();
            let completed = if payload.completed.unwrap_or(false) { 1_f64 } else { 0_f64 };

            let sql = format!("INSERT INTO {table} (id, user_id, title, completed) VALUES (?, ?, ?, ?)");
            let params = [
                JsValue::from_str(&row_id.to_string()),
                JsValue::from_str(&owner_id.to_string()),
                JsValue::from_str(&payload.title),
                JsValue::from_f64(completed),
            ];

            db.prepare(&sql).bind(&params)?.run().await?;

            let created = serde_json::json!({
                "id": row_id,
                "user_id": owner_id,
                "title": payload.title,
                "completed": payload.completed.unwrap_or(false),
            });
            Ok(Response::from_json(&created)?.with_status(201))
        })
    })
}

pub fn read<D: 'static>(table: impl Into<String>, scope: impl Into<String>) -> HandlerFn<D> {
    // Convert to string
    let table = table.into();
    let scope = scope.into();
    Box::new(move |req, ctx| {
        let table = table.clone();
        let scope = scope.clone();
        let scope_self = format!("{}/self", scope);
        let scope_other = format!("{}/other", scope);

        Box::pin(async move {
            let (path, db, user) = match load_db_user(&req, &ctx).await {
                Ok((path, db, user)) => (path, db, user),
                Err(res) => return Ok(res),
            };
            if !validate_table_name(&table) {
                return page_error(path, 404, "Bad Request: invalid table name.");
            }

            let id_other = get_query_param(&req, "id_other")?
                .map(|s| Uuid::parse_str(&s).map_err(|_| worker::Error::RustError("Invalid id_other UUID".into())))
                .transpose()?;

            let owner_id = match resolve_owner_id(&user, id_other, &scope_self, &scope_other, path.clone()) {
                Ok(id) => id,
                Err(resp) => return Ok(resp),
            };

            if let Some(row_id_str) = get_query_param(&req, "id")? {
                let row_id = Uuid::parse_str(&row_id_str).map_err(|_| worker::Error::RustError("Invalid id UUID".into()))?;
                let sql = format!("SELECT * FROM {table} WHERE id = ? AND user_id = ? LIMIT 1");
                let params = [JsValue::from_str(&row_id.to_string()), JsValue::from_str(&owner_id.to_string())];
                let row: Option<JsonValue> = db.prepare(&sql).bind(&params)?.first(None).await?;
                match row {
                    Some(item) => Response::from_json(&item),
                    None => page_error(path, 404, "Not Found"),
                }
            } else {
                let sql = format!("SELECT * FROM {table} WHERE user_id = ?");
                let params = [JsValue::from_str(&owner_id.to_string())];
                let rows: Vec<JsonValue> = db.prepare(&sql).bind(&params)?.all().await?.results()?;
                Response::from_json(&rows)
            }
        })
    })
}

pub fn update<D: 'static>(table: impl Into<String>, scope: impl Into<String>) -> HandlerFn<D> {
    // Convert to string
    let table = table.into();
    let scope = scope.into();
    Box::new(move |mut req, ctx| {
        let table = table.clone();
        let scope = scope.clone();
        let scope_self = format!("{}/self", scope);
        let scope_other = format!("{}/other", scope);

        Box::pin(async move {
            let (path, db, user) = match load_db_user(&req, &ctx).await {
                Ok((path, db, user)) => (path, db, user),
                Err(res) => return Ok(res),
            };
            if !validate_table_name(&table) {
                return page_error(path, 404, "Bad Request: invalid table name.");
            }

            let row_id_str = get_query_param(&req, "id")?.ok_or_else(|| worker::Error::RustError("Missing id query param".into()))?;
            let row_id = Uuid::parse_str(&row_id_str).map_err(|_| worker::Error::RustError("Invalid id UUID".into()))?;

            let payload: UpdatePayload = req.json().await?;
            let owner_id = match resolve_owner_id(&user, payload.id_other, &scope_self, &scope_other, path.clone()) {
                Ok(id) => id,
                Err(resp) => return Ok(resp),
            };

            let mut sets = Vec::new();
            let mut params = Vec::new();

            if let Some(title) = payload.title {
                sets.push("title = ?");
                params.push(JsValue::from_str(&title));
            }
            if let Some(completed) = payload.completed {
                sets.push("completed = ?");
                params.push(JsValue::from_f64(if completed { 1_f64 } else { 0_f64 }));
            }

            if sets.is_empty() {
                return page_error(path, 400, "No fields provided to update");
            }

            params.push(JsValue::from_str(&row_id.to_string()));
            params.push(JsValue::from_str(&owner_id.to_string()));

            let sql = format!("UPDATE {table} SET {} WHERE id = ? AND user_id = ?", sets.join(", "));
            let res = db.prepare(&sql).bind(&params)?.run().await?;
            let changes = res.meta()?.and_then(|m| m.changes).unwrap_or(0);

            if changes == 0 {
                return page_error(path, 404, "Not Found");
            }

            Response::from_json(&serde_json::json!({ "updated": changes }))
        })
    })
}

pub fn delete<D: 'static>(table: impl Into<String>, scope: impl Into<String>) -> HandlerFn<D> {
    // Convert to string
    let table = table.into();
    let scope = scope.into();
    Box::new(move |req, ctx| {
        let table = table.clone();
        let scope = scope.clone();
        let scope_self = format!("{}/self", scope);
        let scope_other = format!("{}/other", scope);

        Box::pin(async move {
            let (path, db, user) = match load_db_user(&req, &ctx).await {
                Ok((path, db, user)) => (path, db, user),
                Err(res) => return Ok(res),
            };
            if !validate_table_name(&table) {
                return page_error(path, 404, "Bad Request: invalid table name.");
            }

            let row_id_str = get_query_param(&req, "id")?.ok_or_else(|| worker::Error::RustError("Missing id query param".into()))?;
            let row_id = Uuid::parse_str(&row_id_str).map_err(|_| worker::Error::RustError("Invalid id UUID".into()))?;

            let id_other = get_query_param(&req, "id_other")?
                .map(|s| Uuid::parse_str(&s).map_err(|_| worker::Error::RustError("Invalid id_other UUID".into())))
                .transpose()?;

            let owner_id = match resolve_owner_id(&user, id_other, &scope_self, &scope_other, path.clone()) {
                Ok(id) => id,
                Err(resp) => return Ok(resp),
            };

            let sql = format!("DELETE FROM {table} WHERE id = ? AND user_id = ?");
            let params = [JsValue::from_str(&row_id.to_string()), JsValue::from_str(&owner_id.to_string())];
            let res = db.prepare(&sql).bind(&params)?.run().await?;
            let changes = res.meta()?.and_then(|m| m.changes).unwrap_or(0);

            if changes == 0 {
                return page_error(path, 404, "Not Found");
            }

            Response::from_json(&serde_json::json!({ "deleted": changes }))
        })
    })
}
