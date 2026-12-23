use activitystreams::{
    collection::OrderedCollection,
    iri_string::types::IriString,
    prelude::*,
};
use axum::{
    extract::{Path, Query, Request},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Router,
};
use presence_common::activity_pub::{context, request::Digest, wants_activitypub};
use presence_common::headers::HeaderMap as PresenceHeaders;
use presence_models::{
    applications::Application,
    blogs::Blog,
    comments::Comment,
    db_conn::DbConn,
    headers::Headers,
    instance::Instance,
    notes::Note,
    organizations::Organization,
    posts::Post,
    users::User,
    ITEMS_PER_PAGE,
};
use serde::{Deserialize, Serialize};

/// Inbox payloads stay within the previous ActivityPub JSON limit, with room
/// above Loco's default body size.
pub(crate) const BODY_LIMIT: usize = 40 * 1024 * 1024;

pub fn router() -> Router {
    Router::new()
        .route("/@/{name}", get(person))
        .route("/@/{name}/", get(person))
        .route("/@/{name}/outbox", get(person_outbox))
        .route("/@/{name}/outbox/", get(person_outbox))
        .route("/@/{name}/followers", get(person_followers))
        .route("/@/{name}/followers/", get(person_followers))
        .route("/@/{name}/inbox", post(person_inbox))
        .route("/@/{name}/inbox/", post(person_inbox))
        .route("/~/{name}", get(blog))
        .route("/~/{name}/", get(blog))
        .route("/~/{name}/outbox", get(blog_outbox))
        .route("/~/{name}/outbox/", get(blog_outbox))
        .route("/~/{blog}/{slug}", get(article))
        .route("/~/{blog}/{slug}/", get(article))
        .route("/~/{blog}/log/{id}", get(note))
        .route("/~/{blog}/log/{id}/", get(note))
        .route("/~/{blog}/{slug}/comment/{id}", get(comment))
        .route("/~/{blog}/{slug}/comment/{id}/", get(comment))
        .route("/o/{name}", get(organization))
        .route("/o/{name}/", get(organization))
        .route("/a/{name}", get(application))
        .route("/a/{name}/", get(application))
        .route("/a/{name}/outbox", get(application_outbox))
        .route("/a/{name}/outbox/", get(application_outbox))
        .route("/a/{name}/followers", get(application_followers))
        .route("/a/{name}/followers/", get(application_followers))
        .route("/a/{name}/inbox", post(application_inbox))
        .route("/a/{name}/inbox/", post(application_inbox))
        .route("/a/{name}/log/{id}", get(application_note))
        .route("/a/{name}/log/{id}/", get(application_note))
        .route("/a/{name}/{slug}", get(application_article))
        .route("/a/{name}/{slug}/", get(application_article))
        .route("/inbox", post(shared_inbox))
        .route("/inbox/", post(shared_inbox))
        .route("/.well-known/webfinger", get(webfinger))
        .route("/.well-known/nodeinfo", get(well_known_nodeinfo))
        .route("/.well-known/host-meta", get(host_meta))
        .route("/nodeinfo/{version}", get(nodeinfo))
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

fn actor_document(headers: &HeaderMap, serve_activitypub: impl FnOnce() -> Response) -> Response {
    if wants_activitypub(headers.get(header::ACCEPT).and_then(|value| value.to_str().ok())) {
        serve_activitypub()
    } else {
        StatusCode::NOT_ACCEPTABLE.into_response()
    }
}

async fn person(Path(name): Path<String>, headers: HeaderMap) -> Response {
    actor_document(&headers, || person_activity(&name))
}

async fn blog(Path(name): Path<String>, headers: HeaderMap) -> Response {
    actor_document(&headers, || blog_activity(&name))
}

async fn organization(Path(name): Path<String>, headers: HeaderMap) -> Response {
    actor_document(&headers, || organization_activity(&name))
}

async fn application(Path(name): Path<String>, headers: HeaderMap) -> Response {
    actor_document(&headers, || application_activity(&name))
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

fn application_activity(name: &str) -> Response {
    let Some(conn) = crate::db_conn() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let Ok(application) = Application::find_by_fqn(&conn, name) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match application.to_activity() {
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

async fn person_followers(Path(name): Path<String>, headers: HeaderMap) -> Response {
    actor_document(&headers, || {
        let Some(conn) = crate::db_conn() else {
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        };
        let Ok(user) = User::find_by_fqn(&conn, &name) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        let Ok(followers) = user.get_followers(&conn) else {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        };
        let followers = followers
            .into_iter()
            .filter_map(|follower| follower.ap_url.parse::<IriString>().ok())
            .collect::<Vec<IriString>>();
        let Ok(id) = user.followers_endpoint.parse::<IriString>() else {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        };
        let mut collection = OrderedCollection::new();
        collection.set_id(id);
        collection.set_total_items(followers.len() as u64);
        collection.set_many_items(followers);
        activity_json(collection)
    })
}

async fn application_followers(Path(name): Path<String>, headers: HeaderMap) -> Response {
    actor_document(&headers, || {
        let Some(conn) = crate::db_conn() else {
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        };
        let Ok(application) = Application::find_by_fqn(&conn, &name) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        let Ok(followers) = application.followers(&conn) else {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        };
        let followers = followers
            .into_iter()
            .filter_map(|follower| follower.follower_id.parse::<IriString>().ok())
            .collect::<Vec<IriString>>();
        let Ok(id) = format!("{}followers", application.ap_url).parse::<IriString>() else {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        };
        let mut collection = OrderedCollection::new();
        collection.set_id(id);
        collection.set_total_items(followers.len() as u64);
        collection.set_many_items(followers);
        activity_json(collection)
    })
}

async fn application_inbox(Path(name): Path<String>, request: Request) -> Response {
    let Some(conn) = crate::db_conn() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let Ok(application) = Application::find_by_fqn(&conn, &name) else {
        return (StatusCode::BAD_REQUEST, "Application not found").into_response();
    };
    inbox_response_for(conn, request, Some(application.ap_url)).await
}

async fn application_outbox(Path(name): Path<String>, Query(query): Query<OutboxQuery>) -> Response {
    let Some(conn) = crate::db_conn() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let Ok(application) = Application::find_by_fqn(&conn, &name) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    match query.page {
        Some(page) => match application.outbox_collection_page(&conn, page_limits(page)) {
            Ok(collection) => activity_json(collection),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        },
        None => match application.outbox_collection(&conn) {
            Ok(collection) => activity_json(collection),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        },
    }
}

async fn application_note(
    Path((name, id)): Path<(String, i32)>,
    headers: HeaderMap,
) -> Response {
    actor_document(&headers, || {
        let Some(conn) = crate::db_conn() else {
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        };
        let Ok(application) = Application::find_by_fqn(&conn, &name) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        let Ok(note) = application.find_note(&conn, id) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        match note.to_activity(&conn) {
            Ok(activity) => activity_json(activity),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    })
}

async fn application_article(
    Path((name, slug)): Path<(String, String)>,
    headers: HeaderMap,
) -> Response {
    actor_document(&headers, || {
        let Some(conn) = crate::db_conn() else {
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        };
        let Ok(application) = Application::find_by_fqn(&conn, &name) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        let Ok(article) = application.find_article(&conn, &slug) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        match article.to_activity(&conn) {
            Ok(activity) => activity_json(activity),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    })
}

async fn article(
    Path((blog, slug)): Path<(String, String)>,
    headers: HeaderMap,
) -> Response {
    actor_document(&headers, || {
        let Some(conn) = crate::db_conn() else {
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        };
        let Ok(blog) = Blog::find_by_fqn(&conn, &blog) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        let Ok(post) = Post::find_by_slug(&conn, &slug, blog.id) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        if !post.published {
            return StatusCode::NOT_FOUND.into_response();
        }
        match post.to_activity(&conn) {
            Ok(activity) => activity_json(activity),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    })
}

async fn note(Path((blog, id)): Path<(String, i32)>, headers: HeaderMap) -> Response {
    actor_document(&headers, || {
        let Some(conn) = crate::db_conn() else {
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        };
        let Ok(blog) = Blog::find_by_fqn(&conn, &blog) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        let Ok(note) = Note::get(&conn, id) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        if note.blog_id != Some(blog.id) {
            return StatusCode::NOT_FOUND.into_response();
        }
        match note.to_activity(&conn) {
            Ok(activity) => activity_json(activity),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    })
}

async fn comment(
    Path((_blog, _slug, id)): Path<(String, String, i32)>,
    headers: HeaderMap,
) -> Response {
    actor_document(&headers, || {
        let Some(conn) = crate::db_conn() else {
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        };
        match Comment::get(&conn, id).and_then(|comment| comment.to_activity(&conn)) {
            Ok(activity) => activity_json(activity),
            Err(_) => StatusCode::NOT_FOUND.into_response(),
        }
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
    match crate::well_known::webfinger_body(query.resource, conn) {
        Ok(body) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/jrd+json")],
            body,
        )
            .into_response(),
        Err(err) => (StatusCode::OK, err).into_response(),
    }
}

async fn well_known_nodeinfo() -> Response {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/jrd+json")],
        crate::well_known::nodeinfo_links(),
    )
        .into_response()
}

async fn host_meta() -> Response {
    crate::well_known::host_meta().into_response()
}

async fn nodeinfo(Path(version): Path<String>) -> Response {
    if version != "2.0" && version != "2.1" {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Some(conn) = crate::db_conn() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let Ok(local_inst) = Instance::get_local() else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let Ok(users) = User::count_local(&conn) else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let Ok(posts) = Post::count_local(&conn) else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let Ok(comments) = Comment::count_local(&conn) else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let mut doc = serde_json::json!({
        "version": version,
        "software": {
            "name": env!("CARGO_PKG_NAME"),
            "version": env!("CARGO_PKG_VERSION"),
        },
        "protocols": ["activitypub"],
        "services": {
            "inbound": [],
            "outbound": []
        },
        "openRegistrations": local_inst.open_registrations,
        "usage": {
            "users": {
                "total": users
            },
            "localPosts": posts,
            "localComments": comments
        },
        "metadata": {
            "nodeName": local_inst.name,
            "nodeDescription": local_inst.short_description
        }
    });
    if version == "2.1" {
        doc["software"]["repository"] = serde_json::json!(env!("CARGO_PKG_REPOSITORY"));
    }
    axum::Json(doc).into_response()
}

async fn person_inbox(Path(name): Path<String>, request: Request) -> Response {
    let Some(conn) = crate::db_conn() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    if User::find_by_fqn(&conn, &name).is_err() {
        return (StatusCode::BAD_REQUEST, "Person not found").into_response();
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
    inbox_response_for(conn, request, None).await
}

async fn inbox_response_for(
    conn: DbConn,
    request: Request,
    expected_follow_target: Option<String>,
) -> Response {
    let (parts, body) = request.into_parts();
    let bytes = match axum::body::to_bytes(body, BODY_LIMIT).await {
        Ok(bytes) => bytes,
        Err(_) => return (StatusCode::BAD_REQUEST, "could not read request body").into_response(),
    };
    // Inbox handling dereferences actors with blocking reqwest. That client
    // cannot start on the Tokio runtime that serves Axum.
    match tokio::task::spawn_blocking(move || {
        handle_inbox_bytes(conn, parts, bytes, expected_follow_target)
    })
    .await
    {
        Ok(Ok(body)) => (StatusCode::OK, body).into_response(),
        Ok(Err(message)) => (StatusCode::BAD_REQUEST, message).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

fn handle_inbox_bytes(
    conn: DbConn,
    parts: axum::http::request::Parts,
    bytes: axum::body::Bytes,
    expected_follow_target: Option<String>,
) -> Result<String, &'static str> {
    let body = std::str::from_utf8(&bytes).map_err(|_| "Invalid JSON")?;
    let value: serde_json::Value = serde_json::from_str(body).map_err(|_| "Invalid JSON")?;
    let digest = Digest::from_body(body);
    let headers = request_headers(&parts);
    crate::inbox::handle_incoming(
        conn,
        value,
        digest,
        headers,
        expected_follow_target.as_deref(),
    )
}

fn request_headers(parts: &axum::http::request::Parts) -> Headers {
    let mut headers = PresenceHeaders::new();
    for (name, value) in parts.headers.iter() {
        if let Ok(value) = value.to_str() {
            headers.insert(name.as_str(), value);
        }
    }
    let uri = parts
        .uri
        .path_and_query()
        .map(|value| value.as_str())
        .unwrap_or("/");
    Headers::from_request(parts.method.as_str(), uri, &headers)
}
