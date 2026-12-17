use serde::Deserialize;
use serde_json::Value as JsonValue;
use std::{future::Future, pin::Pin, sync::Arc};
use uuid::Uuid;
use worker::{
    console_error, console_warn, wasm_bindgen::JsValue, Request, Response, Result, RouteContext,
    Router,
};

use crate::{
    page::page_error,
    schema::{Tables, User, DEFAULT_SCOPE},
    AppState, SESSION_NAME,
};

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

/// Rename cookies then try and get name param from cookie list.
pub fn get_cookie(req: &Request, name: &str) -> Option<String> {
    req.headers()
        .get("Cookie")
        .ok()
        .flatten()
        .and_then(|cookie_header| {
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

pub fn get_query_param(req: &Request, key: &str) -> Option<String> {
    match req.url() {
        Ok(url) => url
            .query_pairs()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.into_owned()),
        Err(_) => None,
    }
}

pub fn resolve_owner_id(
    user: &User,
    id_other: Option<Uuid>,
    scope_self: &str,
    scope_other: &str,
    path: String,
) -> Result<Uuid, Response> {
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

/// Load path onto route context
pub fn load_path(req: &Request, ctx: &mut RouteContext<AppState>) -> Result<(), Response> {
    let url = match req.url() {
        Ok(url) => url,
        Err(err) => {
            console_error!("Error reading url: {err}");
            return Err(page_error("/", 500, "Internal Server Error: error reading url").unwrap());
        }
    };
    let path = url.path().to_string();
    ctx.data.path = Some(path);
    Ok(())
}

/// Load KV Store onto route context
pub fn load_kv(req: &Request, ctx: &mut RouteContext<AppState>) -> Result<(), Response> {
    load_path(req, ctx);
    let kv_id_session_scope = match ctx.kv("ID_SESSION_SCOPE") {
        Ok(a) => a,
        Err(err) => {
            console_error!("Error connecting to KV-ID_SESSION_SCOPE: {err}");
            return Err(page_error(
                ctx.data.path.as_ref().unwrap(),
                500,
                "Internal Server Error: error connecting to kv",
            )
            .unwrap());
        }
    };
    ctx.data.kv_id_session_scope = Some(kv_id_session_scope);
    Ok(())
}

/// Load D1Database onto route context
pub fn load_d1database(req: &Request, ctx: &mut RouteContext<AppState>) -> Result<(), Response> {
    load_path(req, ctx);
    let db = match ctx.d1("DB") {
        Ok(a) => a,
        Err(err) => {
            console_error!("Error connecting to D1Database: {err}");
            return Err(page_error(
                ctx.data.path.as_ref().unwrap(),
                500,
                "Internal Server Error: error connecting to d1database",
            )
            .unwrap());
        }
    };
    ctx.data.d1database = Some(db);
    Ok(())
}

/// Load User onto route context
pub async fn load_user(req: &Request, ctx: &mut RouteContext<AppState>) -> Result<(), Response> {
    load_path(req, ctx);

    // Get id session
    let Some(id_session) = get_cookie(&req, SESSION_NAME) else {
        console_error!("Error reading cookies");
        return Err(page_error(
            ctx.data.path.as_ref().unwrap(),
            500,
            "Internal Server Error: error reading cookies",
        )
        .unwrap());
    };

    // Load database
    load_d1database(req, ctx);

    let sql = "SELECT users.* FROM sessions JOIN users ON sessions.user_id = users.id WHERE sessions.id = ? LIMIT 1";
    let params = [JsValue::from_str(&id_session)];

    match ctx.data.d1database.as_ref() {
        Some(db) => match db.prepare(sql).bind(&params) {
            Ok(stmt) => match stmt.first::<User>(None).await {
                Ok(Some(user)) => {
                    ctx.data.user = Some(user);
                    return Ok(());
                }
                Ok(None) => {}
                Err(err) => {
                    console_warn!("Error reading from D1Database: {err}");
                }
            },
            Err(err) => {
                console_warn!("Error preparing D1 statement: {err}");
            }
        },
        None => {}
    }
    Ok(())
}

/// Get User's scope from Request's id_session and RouteContext's D1Database.
/// This query only gets the User's scope, then checks it.
///
/// Errors with (url-path, status, message)
pub async fn check_scope(
    req: &Request,
    ctx: &RouteContext<AppState>,
    scope: String,
) -> Result<(), Response> {
    // 1. Check if scope is in DEFAULT_SCOPE.
    if DEFAULT_SCOPE.contains(&scope.as_str()) {
        return Ok(());
    }

    load_path(req, &mut ctx);

    // Get id session
    let Some(id_session) = get_cookie(&req, SESSION_NAME) else {
        console_error!("Error reading cookies");
        return Err(page_error(
            ctx.data.path.as_ref().unwrap(),
            500,
            "Internal Server Error: error reading cookies",
        )
        .unwrap());
    };

    // get kv, otherwise handle request error.
    load_kv(req, &mut ctx);
    match ctx.data.kv_id_session_scope {
        Some(kv) => match kv.get(id_session.as_str()).json::<Vec<String>>().await {
            Ok(Some(a)) if a.contains(&scope) => return Ok(()),
            Ok(Some(_)) => {} // try db lookup
            Ok(None) => {}    // try db lookup
            Err(err) => {
                console_error!("Error reading from KV-ID_SESSION_SCOPE: {err}");
                return Err(page_error(
                    ctx.data.path.as_ref().unwrap(),
                    500,
                    "Internal Server Error: error reading cookies",
                )
                .unwrap());
            }
        },
        None => {}
    };

    // 3. Check for entry in session/user table d1database. Check if scope is in user's scope list.

    // Check if scope is in user's scope.
    let db = match ctx.d1("DB") {
        Ok(a) => a,
        Err(err) => {
            console_error!("Error connecting to D1Database: {err}");
            return r1();
        }
    };
    let sql = "SELECT users.scopes FROM sessions JOIN users ON sessions.user_id = users.id WHERE sessions.id = ? LIMIT 1";
    let params = [JsValue::from_str(&id_session)];

    match db.prepare(sql).bind(&params) {
        Ok(stmt) => {
            match stmt.first::<Vec<String>>(None).await {
                Ok(Some(a)) if a.contains(&scope) => {
                    // Add id_session: scope into kv for 60 seconds
                    match kv_id_session_scope.put(id_session.as_str(), a) {
                        Ok(a) => match a.expiration_ttl(60).execute().await {
                            Ok(()) => {}
                            Err(err) => {
                                console_warn!("Error adding to KV ID_SESSION_SCOPE: {err}");
                            }
                        },
                        Err(err) => {
                            console_warn!("Error adding to KV ID_SESSION_SCOPE: {err}");
                        }
                    }

                    return Ok(());
                }
                Ok(Some(_)) | Ok(None) => {} // invalid scope
                Err(err) => {
                    console_warn!("Error reading from D1Database: {err}");
                    return r1();
                }
            }
        }
        Err(err) => {
            console_warn!("Error preparing D1 statement: {err}");
            return r1();
        }
    }

    // Default of invalid scope
    r2()
}

pub type HandlerFn<D> = Box<
    dyn Fn(Request, RouteContext<D>) -> Pin<Box<dyn Future<Output = Result<Response>> + 'static>>,
>;

/// Check scope before running route function.
pub fn with_scope<D, F>(scope: impl Into<String>, route: F) -> HandlerFn<D>
where
    D: 'static,
    F: Fn(Request, RouteContext<D>) -> Result<Response> + 'static,
{
    with_scope_async(scope, move |req, ctx| {
        let result = route(req, ctx);
        Box::pin(async move { result })
    })
}

/// Check scope before running route function.
pub fn with_scope_async<D, F>(scope: impl Into<String>, route: F) -> HandlerFn<D>
where
    D: 'static,
    F: Fn(Request, RouteContext<D>) -> Pin<Box<dyn Future<Output = Result<Response>> + 'static>>
        + 'static,
{
    let scope = scope.into();
    let route = Arc::new(route);

    Box::new(move |req, ctx| {
        let scope = scope.clone();
        let route = Arc::clone(&route);

        Box::pin(async move {
            match check_scope(&req, &ctx, scope).await {
                Ok(_) => route(req, ctx).await,
                Err(res) => res,
            }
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
            // Get url and path, otherwise handle request error.
            let url = match req.url() {
                Ok(url) => url,
                Err(err) => {
                    console_error!("Error reading url: {err}");
                    return page_error("/", 500, "Internal Server Error");
                }
            };
            let path = url.path();

            // Table name must be valid
            if Tables::is_valid(&table) {
                return page_error(path, 404, "Bad Request: invalid table name.");
            }

            // Check scope
            let user = match get_user(&req, &ctx).await {
                Ok(user) => user,
                Err((path, status, message)) => {
                    return page_error(path, status, message);
                }
            };

            if !user.has_scope(&scope) {
                return page_error(path, 401, "Unauthorized: invalid scope");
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

            let owner_id =
                match resolve_owner_id(&user, payload.id_other, &scope_self, &scope_other, path) {
                    Ok(id) => id,
                    Err(resp) => return Ok(resp),
                };

            let row_id = Uuid::new_v4();
            let completed = if payload.completed.unwrap_or(false) {
                1_f64
            } else {
                0_f64
            };

            let sql =
                format!("INSERT INTO {table} (id, user_id, title, completed) VALUES (?, ?, ?, ?)");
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
                .map(|s| {
                    Uuid::parse_str(&s)
                        .map_err(|_| worker::Error::RustError("Invalid id_other UUID".into()))
                })
                .transpose()?;

            let owner_id =
                match resolve_owner_id(&user, id_other, &scope_self, &scope_other, path.clone()) {
                    Ok(id) => id,
                    Err(resp) => return Ok(resp),
                };

            if let Some(row_id_str) = get_query_param(&req, "id")? {
                let row_id = Uuid::parse_str(&row_id_str)
                    .map_err(|_| worker::Error::RustError("Invalid id UUID".into()))?;
                let sql = format!("SELECT * FROM {table} WHERE id = ? AND user_id = ? LIMIT 1");
                let params = [
                    JsValue::from_str(&row_id.to_string()),
                    JsValue::from_str(&owner_id.to_string()),
                ];
                let row: Option<JsonValue> = db.prepare(&sql).bind(&params)?.first(None).await?;
                match row {
                    Some(item) => Response::from_json(&item),
                    None => page_error(path, 404, "Not Found"),
                }
            } else {
                let sql = format!("SELECT * FROM {table} WHERE user_id = ?");
                let params = [JsValue::from_str(&owner_id.to_string())];
                let rows: Vec<JsonValue> =
                    db.prepare(&sql).bind(&params)?.all().await?.results()?;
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

            let row_id_str = get_query_param(&req, "id")?
                .ok_or_else(|| worker::Error::RustError("Missing id query param".into()))?;
            let row_id = Uuid::parse_str(&row_id_str)
                .map_err(|_| worker::Error::RustError("Invalid id UUID".into()))?;

            let payload: UpdatePayload = req.json().await?;
            let owner_id = match resolve_owner_id(
                &user,
                payload.id_other,
                &scope_self,
                &scope_other,
                path.clone(),
            ) {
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

            let sql = format!(
                "UPDATE {table} SET {} WHERE id = ? AND user_id = ?",
                sets.join(", ")
            );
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

            let row_id_str = get_query_param(&req, "id")?
                .ok_or_else(|| worker::Error::RustError("Missing id query param".into()))?;
            let row_id = Uuid::parse_str(&row_id_str)
                .map_err(|_| worker::Error::RustError("Invalid id UUID".into()))?;

            let id_other = get_query_param(&req, "id_other")?
                .map(|s| {
                    Uuid::parse_str(&s)
                        .map_err(|_| worker::Error::RustError("Invalid id_other UUID".into()))
                })
                .transpose()?;

            let owner_id =
                match resolve_owner_id(&user, id_other, &scope_self, &scope_other, path.clone()) {
                    Ok(id) => id,
                    Err(resp) => return Ok(resp),
                };

            let sql = format!("DELETE FROM {table} WHERE id = ? AND user_id = ?");
            let params = [
                JsValue::from_str(&row_id.to_string()),
                JsValue::from_str(&owner_id.to_string()),
            ];
            let res = db.prepare(&sql).bind(&params)?.run().await?;
            let changes = res.meta()?.and_then(|m| m.changes).unwrap_or(0);

            if changes == 0 {
                return page_error(path, 404, "Not Found");
            }

            Response::from_json(&serde_json::json!({ "deleted": changes }))
        })
    })
}
