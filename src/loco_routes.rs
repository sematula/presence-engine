use axum::{
    extract::{Path, Query, Request},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Router,
};
use axum::body::Bytes;
use presence_common::activity_pub::request::Digest;
use presence_models::{db_conn::DbConn, headers::Headers};
use rocket::http::{Header as RocketHeader, HeaderMap as RocketHeaderMap};
use rocket::serde::json::Json;
use presence_common::activity_pub::{ap_accept_header, context};
use presence_models::{blogs::Blog, organizations::Organization, users::User, ITEMS_PER_PAGE};
use serde::{Deserialize, Serialize};

pub fn router() -> Router {
    Router::new()
        .route("/@/{name}", get(person))
        .route("/@/{name}/outbox", get(person_outbox))
        .route("/~/{name}", get(blog))
        .route("/~/{name}/outbox", get(blog_outbox))
        .route("/o/{name}", get(organization))
        .route("/@/{name}/inbox", post(person_inbox))
        .route("/inbox", post(shared_inbox))
        .route("/.well-known/webfinger", get(webfinger))
}

#[derive(Deserialize)]
struct WebfingerQuery {
    resource: String,
}

#[derive(Deserialize)]
struct OutboxQuery {
    page: Option<i32>,
}

fn page_limits(page: i32) -> (i32, i32) {
    ((page - 1) * ITEMS_PER_PAGE, page * ITEMS_PER_PAGE)
}

async fn actor_document(
    request: Request,
    serve_activitypub: impl FnOnce() -> Response,
) -> Response {
    if wants_activitypub(request.headers()) {
        serve_activitypub()
    } else {
        crate::rocket_bridge::proxy_to_rocket(request).await
    }
}

async fn person(Path(name): Path<String>, request: Request) -> Response {
    actor_document(request, || person_activity(&name)).await
}

async fn blog(Path(name): Path<String>, request: Request) -> Response {
    actor_document(request, || blog_activity(&name)).await
}

async fn organization(Path(name): Path<String>, request: Request) -> Response {
    actor_document(request, || organization_activity(&name)).await
}

fn person_activity(name: &str) -> Response {
    let Some(conn) = crate::db_conn() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let Ok(user) = User::find_by_fqn(&conn, name) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match user.to_activity(&conn) {
        Ok(activity) => activity_json(activity),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

fn blog_activity(name: &str) -> Response {
    let Some(conn) = crate::db_conn() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let Ok(blog) = Blog::find_by_fqn(&conn, name) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match blog.to_activity(&conn) {
        Ok(activity) => activity_json(activity),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn person_outbox(Path(name): Path<String>, Query(query): Query<OutboxQuery>) -> Response {
    let Some(conn) = crate::db_conn() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let Ok(user) = User::find_by_fqn(&conn, &name) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match query.page {
        Some(page) => match user.outbox_collection_page(&conn, page_limits(page)) {
            Ok(collection) => activity_json(collection),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        },
        None => match user.outbox_collection(&conn) {
            Ok(collection) => activity_json(collection),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        },
    }
}

async fn blog_outbox(Path(name): Path<String>, Query(query): Query<OutboxQuery>) -> Response {
    let Some(conn) = crate::db_conn() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let Ok(blog) = Blog::find_by_fqn(&conn, &name) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match query.page {
        Some(page) => match blog.outbox_collection_page(&conn, page_limits(page)) {
            Ok(collection) => activity_json(collection),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        },
        None => match blog.outbox_collection(&conn) {
            Ok(collection) => activity_json(collection),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        },
    }
}

fn organization_activity(name: &str) -> Response {
    let Some(conn) = crate::db_conn() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let Ok(org) = Organization::find_by_fqn(&conn, name) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match org.to_activity() {
        Ok(activity) => activity_json(activity),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

fn wants_activitypub(headers: &HeaderMap) -> bool {
    let Some(accept) = headers.get(header::ACCEPT).and_then(|value| value.to_str().ok()) else {
        return false;
    };
    accept.split(',').any(|part| {
        let media = part.trim();
        ap_accept_header().iter().any(|candidate| media == *candidate)
    })
}

fn activity_json<T: Serialize>(object: T) -> Response {
    let mut json = match serde_json::to_value(&object) {
        Ok(json) => json,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    json["@context"] = context();
    match serde_json::to_string(&json) {
        Ok(body) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/activity+json")],
            body,
        )
            .into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn webfinger(Query(query): Query<WebfingerQuery>) -> Response {
    let Some(conn) = crate::db_conn() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    match crate::routes::well_known::webfinger_body(query.resource, conn) {
        Ok(body) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/jrd+json")],
            body,
        )
            .into_response(),
        Err(err) => (StatusCode::OK, err).into_response(),
    }
}

async fn person_inbox(Path(name): Path<String>, request: Request) -> Response {
    let Some(conn) = crate::db_conn() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    if User::find_by_fqn(&conn, &name).is_err() {
        return (StatusCode::BAD_REQUEST, "User not found").into_response();
    }
    inbox_response(conn, request).await
}

async fn shared_inbox(request: Request) -> Response {
    let Some(conn) = crate::db_conn() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    inbox_response(conn, request).await
}

async fn inbox_response(conn: DbConn, request: Request) -> Response {
    let (parts, body) = request.into_parts();
    let bytes = match axum::body::to_bytes(body, crate::rocket_bridge::PROXY_BODY_LIMIT).await {
        Ok(bytes) => bytes,
        Err(_) => return (StatusCode::BAD_REQUEST, "could not read request body").into_response(),
    };
    match handle_inbox_bytes(conn, &parts, bytes) {
        Ok(body) => (StatusCode::OK, body).into_response(),
        Err(message) => (StatusCode::BAD_REQUEST, message).into_response(),
    }
}

fn handle_inbox_bytes(
    conn: DbConn,
    parts: &axum::http::request::Parts,
    bytes: Bytes,
) -> Result<String, &'static str> {
    let body = std::str::from_utf8(&bytes).map_err(|_| "Invalid JSON")?;
    let value: serde_json::Value = serde_json::from_str(body).map_err(|_| "Invalid JSON")?;
    let digest = Digest::from_body(body);
    let headers = rocket_headers(parts);
    crate::inbox::handle_incoming(
        conn,
        crate::inbox::SignedJson(digest, Json(value)),
        Headers(headers),
    )
    .map_err(|err| err.0)
}

fn rocket_headers(parts: &axum::http::request::Parts) -> RocketHeaderMap<'static> {
    let mut headers = RocketHeaderMap::new();
    for (name, value) in parts.headers.iter() {
        if let Ok(value) = value.to_str() {
            headers.add(RocketHeader::new(
                name.as_str().to_string(),
                value.to_string(),
            ));
        }
    }
    let uri = parts
        .uri
        .path_and_query()
        .map(|value| value.as_str())
        .unwrap_or("/");
    headers.add(RocketHeader::new(
        "(request-target)",
        format!("{} {}", parts.method.as_str().to_lowercase(), uri),
    ));
    headers
}
