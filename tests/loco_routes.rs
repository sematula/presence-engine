use chrono::{DateTime, Utc};
use diesel::Connection;
use loco_rs::testing::prelude::*;
use openssl::{
    hash::MessageDigest,
    pkey::PKey,
    rsa::Rsa,
    sign::Verifier,
};
use presence::app::App;
use presence_common::{
    activity_pub::{
        request::{signature, Digest},
        sign::{gen_keypair, Signer},
    },
    utils::random_hex,
};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, SystemTime};
use presence_models::{
    applications::Application,
    blogs::{Blog, NewBlog},
    instance::Instance,
    notes::Note,
    organizations::Organization,
    posts::{NewPost, Post},
    safe_string::SafeString,
    users::{NewUser, Role, User},
    Connection as Conn, CONFIG,
};

static TEST_LOCK: Mutex<()> = Mutex::new(());

fn serial_test() -> MutexGuard<'static, ()> {
    TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn db() -> Conn {
    Conn::establish(CONFIG.database_url.as_str()).expect("Presence database")
}

fn seed_person() -> String {
    let conn = db();
    Instance::cache_local(&conn);
    let username = format!("p{}", &random_hex()[..12]);
    NewUser::new_local(
        &conn,
        username.clone(),
        username.clone(),
        Role::Normal,
        "",
        format!("{username}@example.test"),
        Some(presence_models::users::User::hash_pass("change-me").unwrap()),
    )
    .expect("local Person");
    username
}

fn seed_blog() -> String {
    let conn = db();
    Instance::cache_local(&conn);
    let actor_id = format!("b{}", &random_hex()[..12]);
    let instance = Instance::get_local().expect("local instance");
    let blog = Blog::insert(
        &conn,
        NewBlog::new_local(
            actor_id.clone(),
            actor_id.clone(),
            String::new(),
            instance.id,
        )
        .expect("local Blog"),
    )
    .expect("insert Blog");
    blog.fqn
}

fn seed_organization() -> String {
    let conn = db();
    Instance::cache_local(&conn);
    let actor_id = format!("o{}", &random_hex()[..12]);
    let instance = Instance::get_local().expect("local instance");
    let org = Organization::insert(
        &conn,
        Organization::new_local(
            actor_id.clone(),
            actor_id.clone(),
            String::new(),
            instance.id,
        )
        .expect("local Organization"),
    )
    .expect("insert Organization");
    org.fqn
}

fn seed_application() -> String {
    let conn = db();
    Instance::cache_local(&conn);
    let actor_id = format!("a{}", &random_hex()[..12]);
    let instance = Instance::get_local().expect("local instance");
    let application = Application::insert(
        &conn,
        Application::new_local(
            actor_id.clone(),
            actor_id.clone(),
            String::new(),
            instance.id,
        )
        .expect("local Application"),
    )
    .expect("insert Application");
    application.fqn
}

const AP_ACCEPT: &str = "application/activity+json";

fn prs_bin() -> PathBuf {
    if let Ok(path) = std::env::var("PRS_BIN") {
        return PathBuf::from(path);
    }
    let mut dir = std::env::current_exe().expect("test binary");
    loop {
        let candidate = dir.join("prs");
        if candidate.is_file() {
            return candidate;
        }
        if !dir.pop() {
            break;
        }
    }
    PathBuf::from("prs")
}

fn run_prs(args: &[&str]) -> String {
    let output = Command::new(prs_bin())
        .args(args)
        .output()
        .unwrap_or_else(|err| panic!("run prs {}: {err}", args.join(" ")));
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "prs {} failed\nstdout:\n{stdout}\nstderr:\n{stderr}",
        args.join(" ")
    );
    stdout
}

fn json_contains_id(value: &serde_json::Value, id: &str) -> bool {
    match value {
        serde_json::Value::String(text) => text == id,
        serde_json::Value::Array(items) => items.iter().any(|item| json_contains_id(item, id)),
        serde_json::Value::Object(map) => map.values().any(|item| json_contains_id(item, id)),
        _ => false,
    }
}

#[tokio::test]
async fn loco_serves_person_actor_document() {
    let _serial = serial_test();
    let username = seed_person();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request
            .get(&format!("/@/{username}/"))
            .add_header("Accept", AP_ACCEPT)
            .await;
        response.assert_status_ok();
        assert_eq!(response.content_type(), "application/activity+json");
        let body: serde_json::Value = serde_json::from_str(&response.text()).unwrap();
        assert_eq!(body["type"], "Person");
        assert_eq!(body["preferredUsername"], username);

        let slashless = request
            .get(&format!("/@/{username}"))
            .add_header("Accept", AP_ACCEPT)
            .await;
        slashless.assert_status_ok();
        assert_eq!(slashless.content_type(), "application/activity+json");
    })
    .await;
}

#[tokio::test]
async fn loco_serves_blog_actor_document() {
    let _serial = serial_test();
    let actor_id = seed_blog();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request
            .get(&format!("/~/{actor_id}/"))
            .add_header("Accept", AP_ACCEPT)
            .await;
        response.assert_status_ok();
        assert_eq!(response.content_type(), "application/activity+json");
        let body: serde_json::Value = serde_json::from_str(&response.text()).unwrap();
        assert_eq!(body["type"], "Group");
        assert_eq!(body["preferredUsername"], actor_id);
    })
    .await;
}

#[tokio::test]
async fn loco_serves_organization_actor_document() {
    let _serial = serial_test();
    let actor_id = seed_organization();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request
            .get(&format!("/o/{actor_id}/"))
            .add_header("Accept", AP_ACCEPT)
            .await;
        response.assert_status_ok();
        assert_eq!(response.content_type(), "application/activity+json");
        let body: serde_json::Value = serde_json::from_str(&response.text()).unwrap();
        assert_eq!(body["type"], "Organization");
        assert_eq!(body["preferredUsername"], actor_id);
    })
    .await;
}

#[tokio::test]
async fn loco_serves_application_actor_document() {
    let _serial = serial_test();
    let actor_id = seed_application();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request
            .get(&format!("/a/{actor_id}/"))
            .add_header("Accept", AP_ACCEPT)
            .await;
        response.assert_status_ok();
        assert_eq!(response.content_type(), "application/activity+json");
        let body: serde_json::Value = serde_json::from_str(&response.text()).unwrap();
        assert_eq!(body["type"], "Application");
        assert_eq!(body["preferredUsername"], actor_id);
        assert!(
            body["inbox"]
                .as_str()
                .expect("Application inbox")
                .contains(&format!("/a/{actor_id}/inbox")),
            "actor document advertises inbox"
        );
        assert!(
            body["outbox"]
                .as_str()
                .expect("Application outbox")
                .contains(&format!("/a/{actor_id}/outbox")),
            "actor document advertises outbox"
        );
        assert!(
            body["publicKey"]["publicKeyPem"]
                .as_str()
                .expect("Application public key")
                .contains("BEGIN PUBLIC KEY"),
            "actor document advertises the Application public key"
        );

        let slashless = request
            .get(&format!("/a/{actor_id}"))
            .add_header("Accept", AP_ACCEPT)
            .await;
        slashless.assert_status_ok();
        assert_eq!(slashless.content_type(), "application/activity+json");
    })
    .await;
}

#[tokio::test]
async fn loco_serves_person_outbox() {
    let _serial = serial_test();
    let username = seed_person();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request.get(&format!("/@/{username}/outbox")).await;
        response.assert_status_ok();
        assert_eq!(response.content_type(), "application/activity+json");
        let body: serde_json::Value = serde_json::from_str(&response.text()).unwrap();
        assert_eq!(body["type"], "OrderedCollection");

        let page = request
            .get(&format!("/@/{username}/outbox?page=1"))
            .await;
        page.assert_status_ok();
        let page_body: serde_json::Value = serde_json::from_str(&page.text()).unwrap();
        assert_eq!(page_body["type"], "OrderedCollectionPage");
    })
    .await;
}

#[tokio::test]
async fn loco_serves_blog_outbox() {
    let _serial = serial_test();
    let actor_id = seed_blog();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request.get(&format!("/~/{actor_id}/outbox")).await;
        response.assert_status_ok();
        assert_eq!(response.content_type(), "application/activity+json");
        let body: serde_json::Value = serde_json::from_str(&response.text()).unwrap();
        assert_eq!(body["type"], "OrderedCollection");
    })
    .await;
}

#[tokio::test]
async fn loco_serves_application_webfinger() {
    let _serial = serial_test();
    let actor_id = seed_application();
    let resource = format!("acct:{actor_id}@{}", CONFIG.base_url);
    request::<App, _, _>(|request, _ctx| async move {
        let response = request
            .get(&format!("/.well-known/webfinger?resource={resource}"))
            .await;
        response.assert_status_ok();
        let body: serde_json::Value = serde_json::from_str(&response.text()).unwrap();
        assert_eq!(
            body["subject"],
            format!("acct:{actor_id}@{}", CONFIG.base_url)
        );
        let self_link = body["links"]
            .as_array()
            .expect("WebFinger links")
            .iter()
            .find(|link| link["rel"] == "self")
            .expect("Application self link");
        assert_eq!(self_link["type"], "application/activity+json");
        assert!(
            self_link["href"]
                .as_str()
                .expect("Application actor ID")
                .contains(&format!("/a/{actor_id}/")),
            "WebFinger self link is the canonical Application ID"
        );
    })
    .await;
}

#[tokio::test]
async fn loco_serves_person_webfinger() {
    let _serial = serial_test();
    let username = seed_person();
    let resource = format!("acct:{username}@{}", CONFIG.base_url);
    request::<App, _, _>(|request, _ctx| async move {
        let response = request
            .get(&format!("/.well-known/webfinger?resource={resource}"))
            .await;
        response.assert_status_ok();
        let body: serde_json::Value = serde_json::from_str(&response.text()).unwrap();
        assert_eq!(
            body["subject"],
            format!("acct:{username}@{}", CONFIG.base_url)
        );
    })
    .await;
}

#[tokio::test]
async fn loco_person_inbox_rejects_activity_without_actor() {
    let _serial = serial_test();
    let username = seed_person();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request
            .post(&format!("/@/{username}/inbox"))
            .content_type("application/activity+json")
            .text("{}")
            .await;
        response.assert_status_bad_request();
        assert!(response.text().contains("Missing actor id"));
    })
    .await;
}

#[tokio::test]
async fn loco_shared_inbox_rejects_activity_without_actor() {
    let _serial = serial_test();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request
            .post("/inbox")
            .content_type("application/activity+json")
            .text("{}")
            .await;
        response.assert_status_bad_request();
        assert!(response.text().contains("Missing actor id"));
    })
    .await;
}

#[tokio::test]
async fn loco_shared_inbox_rejects_unknown_actor_without_closing() {
    let _serial = serial_test();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request
            .post("/inbox")
            .content_type("application/activity+json")
            .text(r#"{"actor":"https://remote.example/actor"}"#)
            .await;
        response.assert_status_bad_request();
        assert!(
            !response.text().is_empty(),
            "inbox should answer instead of dropping the connection"
        );
    })
    .await;
}

#[tokio::test]
async fn loco_unsigned_application_get_returns_activitypub() {
    let _serial = serial_test();
    let actor_id = seed_application();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request.get(&format!("/a/{actor_id}/")).await;
        response.assert_status_ok();
        assert_eq!(response.content_type(), "application/activity+json");
        let body: serde_json::Value = serde_json::from_str(&response.text()).unwrap();
        assert_eq!(body["type"], "Application");
        assert_eq!(body["preferredUsername"], actor_id);
    })
    .await;
}

#[tokio::test]
async fn loco_unsigned_person_get_returns_activitypub() {
    let _serial = serial_test();
    let username = seed_person();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request.get(&format!("/@/{username}/")).await;
        response.assert_status_ok();
        assert_eq!(response.content_type(), "application/activity+json");
        let body: serde_json::Value = serde_json::from_str(&response.text()).unwrap();
        assert_eq!(body["type"], "Person");
        assert_eq!(body["preferredUsername"], username);
    })
    .await;
}

#[tokio::test]
async fn prs_publishes_application_article_without_a_blog() {
    let _serial = serial_test();
    let actor_id = seed_application();
    let slug = format!("hello-{}", &random_hex()[..8]);
    run_prs(&[
        "applications",
        "article",
        "-n",
        &actor_id,
        "-t",
        "Hello Application",
        "-c",
        "Body of the article",
        "--slug",
        &slug,
    ]);
    request::<App, _, _>({
        let actor_id = actor_id.clone();
        let slug = slug.clone();
        |request, _ctx| async move {
            let response = request.get(&format!("/a/{actor_id}/{slug}/")).await;
            response.assert_status_ok();
            assert_eq!(response.content_type(), "application/activity+json");
            let body: serde_json::Value = serde_json::from_str(&response.text()).unwrap();
            assert_eq!(body["type"], "Article");
            assert_eq!(body["name"], "Hello Application");
            let id = body["id"].as_str().expect("Article id");
            assert!(
                id.ends_with(&format!("/a/{actor_id}/{slug}/")),
                "canonical Article ID keeps the trailing slash: {}",
                id
            );
            assert!(
                body["content"]
                    .as_str()
                    .expect("Article content")
                    .contains("Body of the article"),
                "Article content is the published body"
            );
            assert!(
                body["attributedTo"]
                    .as_array()
                    .expect("Article attributedTo")
                    .iter()
                    .any(|value| value
                        .as_str()
                        .is_some_and(|url| url.contains(&format!("/a/{actor_id}/")))),
                "Article is attributed to the Application"
            );

            let slashless = request.get(&format!("/a/{actor_id}/{slug}")).await;
            slashless.assert_status_ok();
            assert_eq!(slashless.content_type(), "application/activity+json");
        }
    })
    .await;
}

#[tokio::test]
async fn prs_publishes_application_note_without_a_blog() {
    let _serial = serial_test();
    let actor_id = seed_application();
    let stdout = run_prs(&[
        "applications",
        "note",
        "-n",
        &actor_id,
        "-c",
        "A short Application update",
    ]);
    let note_url = stdout
        .lines()
        .find_map(|line| line.strip_prefix("Published note "))
        .expect("prs prints the published note URL")
        .to_string();
    let note_path = note_url
        .split("/a/")
        .nth(1)
        .map(|rest| format!("/a/{rest}"))
        .expect("note URL uses the Application path");
    request::<App, _, _>({
        let actor_id = actor_id.clone();
        |request, _ctx| async move {
            let response = request.get(&note_path).await;
            response.assert_status_ok();
            assert_eq!(response.content_type(), "application/activity+json");
            let body: serde_json::Value = serde_json::from_str(&response.text()).unwrap();
            assert_eq!(body["type"], "Note");
            let id = body["id"].as_str().expect("Note id");
            assert!(
                id.ends_with('/'),
                "canonical Note ID keeps the trailing slash: {}",
                id
            );
            assert!(
                id.contains(&format!("/a/{actor_id}/log/")),
                "Note ID follows the Application log path: {}",
                id
            );
            assert!(
                body["content"]
                    .as_str()
                    .expect("Note content")
                    .contains("A short Application update"),
                "Note content is the published body"
            );
            assert!(
                body["attributedTo"]
                    .as_array()
                    .expect("Note attributedTo")
                    .iter()
                    .any(|value| value
                        .as_str()
                        .is_some_and(|url| url.contains(&format!("/a/{actor_id}/")))),
                "Note is attributed to the Application"
            );
        }
    })
    .await;
}

#[tokio::test]
async fn application_outbox_lists_published_articles_and_notes() {
    let _serial = serial_test();
    let actor_id = seed_application();
    let slug = format!("listed-{}", &random_hex()[..8]);
    run_prs(&[
        "applications",
        "article",
        "-n",
        &actor_id,
        "-t",
        "Listed Article",
        "-c",
        "Article in the outbox",
        "--slug",
        &slug,
    ]);
    let note_stdout = run_prs(&[
        "applications",
        "note",
        "-n",
        &actor_id,
        "-c",
        "Note in the outbox",
    ]);
    let note_url = note_stdout
        .lines()
        .find_map(|line| line.strip_prefix("Published note "))
        .expect("prs prints the published note URL")
        .to_string();
    request::<App, _, _>({
        let actor_id = actor_id.clone();
        let slug = slug.clone();
        |request, _ctx| async move {
            let article = request.get(&format!("/a/{actor_id}/{slug}/")).await;
            article.assert_status_ok();
            let article_body: serde_json::Value = serde_json::from_str(&article.text()).unwrap();
            let article_id = article_body["id"].as_str().expect("Article id").to_string();

            let response = request.get(&format!("/a/{actor_id}/outbox")).await;
            response.assert_status_ok();
            assert_eq!(response.content_type(), "application/activity+json");
            let body: serde_json::Value = serde_json::from_str(&response.text()).unwrap();
            assert_eq!(body["type"], "OrderedCollection");
            assert_eq!(body["totalItems"], 2);
            assert!(
                body["first"]
                    .as_str()
                    .expect("outbox first page")
                    .contains("/outbox?page=1"),
                "outbox is a paged OrderedCollection"
            );

            let page = request
                .get(&format!("/a/{actor_id}/outbox?page=1"))
                .await;
            page.assert_status_ok();
            let page_body: serde_json::Value = serde_json::from_str(&page.text()).unwrap();
            assert_eq!(page_body["type"], "OrderedCollectionPage");
            assert!(
                json_contains_id(&page_body, &article_id),
                "outbox page lists the published article"
            );
            assert!(
                json_contains_id(&page_body, &note_url),
                "outbox page lists the published note"
            );
        }
    })
    .await;
}

#[tokio::test]
async fn prs_update_changes_the_fetched_application_object() {
    let _serial = serial_test();
    let actor_id = seed_application();
    let slug = format!("edit-{}", &random_hex()[..8]);
    run_prs(&[
        "applications",
        "article",
        "-n",
        &actor_id,
        "-t",
        "Original Title",
        "-c",
        "Original article body",
        "--slug",
        &slug,
    ]);
    let note_stdout = run_prs(&[
        "applications",
        "note",
        "-n",
        &actor_id,
        "-c",
        "Original note body",
    ]);
    let note_url = note_stdout
        .lines()
        .find_map(|line| line.strip_prefix("Published note "))
        .expect("prs prints the published note URL")
        .to_string();
    let note_path = note_url
        .find("/a/")
        .map(|idx| note_url[idx..].to_string())
        .expect("note URL uses the Application path");
    let note_id = note_path
        .rsplit('/')
        .find(|part| !part.is_empty())
        .expect("note id")
        .to_string();
    run_prs(&[
        "applications",
        "update",
        "-n",
        &actor_id,
        "--slug",
        &slug,
        "-t",
        "Updated Title",
        "-c",
        "Updated article body",
    ]);
    run_prs(&[
        "applications",
        "update",
        "-n",
        &actor_id,
        "--note",
        &note_id,
        "-c",
        "Updated note body",
    ]);
    request::<App, _, _>({
        let actor_id = actor_id.clone();
        let slug = slug.clone();
        |request, _ctx| async move {
            let article = request.get(&format!("/a/{actor_id}/{slug}/")).await;
            article.assert_status_ok();
            let article_body: serde_json::Value = serde_json::from_str(&article.text()).unwrap();
            assert_eq!(article_body["name"], "Updated Title");
            assert!(
                article_body["content"]
                    .as_str()
                    .expect("Article content")
                    .contains("Updated article body"),
                "update changes the fetched article"
            );

            let note = request.get(&note_path).await;
            note.assert_status_ok();
            let note_body: serde_json::Value = serde_json::from_str(&note.text()).unwrap();
            assert!(
                note_body["content"]
                    .as_str()
                    .expect("Note content")
                    .contains("Updated note body"),
                "update changes the fetched note"
            );
        }
    })
    .await;
}

#[tokio::test]
async fn prs_delete_withdraws_application_objects_from_the_outbox() {
    let _serial = serial_test();
    let actor_id = seed_application();
    let slug = format!("gone-{}", &random_hex()[..8]);
    run_prs(&[
        "applications",
        "article",
        "-n",
        &actor_id,
        "-t",
        "Doomed Article",
        "-c",
        "This article will be deleted",
        "--slug",
        &slug,
    ]);
    let note_stdout = run_prs(&[
        "applications",
        "note",
        "-n",
        &actor_id,
        "-c",
        "This note will be deleted",
    ]);
    let note_url = note_stdout
        .lines()
        .find_map(|line| line.strip_prefix("Published note "))
        .expect("prs prints the published note URL")
        .to_string();
    let note_path = note_url
        .find("/a/")
        .map(|idx| note_url[idx..].to_string())
        .expect("note URL uses the Application path");
    let note_id = note_path
        .rsplit('/')
        .find(|part| !part.is_empty())
        .expect("note id")
        .to_string();
    run_prs(&[
        "applications",
        "delete",
        "-n",
        &actor_id,
        "--slug",
        &slug,
    ]);
    run_prs(&[
        "applications",
        "delete",
        "-n",
        &actor_id,
        "--note",
        &note_id,
    ]);
    request::<App, _, _>({
        let actor_id = actor_id.clone();
        let slug = slug.clone();
        |request, _ctx| async move {
            let article = request.get(&format!("/a/{actor_id}/{slug}/")).await;
            assert_eq!(article.status_code(), 404);

            let note = request.get(&note_path).await;
            assert_eq!(note.status_code(), 404);

            let outbox = request.get(&format!("/a/{actor_id}/outbox")).await;
            outbox.assert_status_ok();
            let body: serde_json::Value = serde_json::from_str(&outbox.text()).unwrap();
            assert_eq!(body["totalItems"], 0);

            let page = request
                .get(&format!("/a/{actor_id}/outbox?page=1"))
                .await;
            page.assert_status_ok();
            let page_body: serde_json::Value = serde_json::from_str(&page.text()).unwrap();
            assert!(
                !json_contains_id(&page_body, &note_url),
                "delete withdraws the note from the outbox"
            );
            let items = page_body["items"].as_array().cloned().unwrap_or_default();
            assert!(
                items.iter().all(|item| {
                    item["name"].as_str() != Some("Doomed Article")
                        && item["object"]["name"].as_str() != Some("Doomed Article")
                }),
                "delete withdraws the article from the outbox"
            );
        }
    })
    .await;
}

#[tokio::test]
async fn blog_article_and_note_publishing_still_works() {
    let _serial = serial_test();
    let conn = db();
    Instance::cache_local(&conn);
    let username = format!("p{}", &random_hex()[..12]);
    NewUser::new_local(
        &conn,
        username.clone(),
        username.clone(),
        Role::Normal,
        "",
        format!("{username}@example.test"),
        Some(User::hash_pass("change-me").unwrap()),
    )
    .expect("local Person");
    let author = User::find_by_fqn(&conn, &username).expect("Person");
    let actor_id = seed_blog();
    let blog = Blog::find_by_fqn(&conn, &actor_id).expect("Blog");
    let slug = format!("blog-{}", &random_hex()[..8]);
    Post::insert(
        &conn,
        NewPost {
            blog_id: blog.id,
            slug: slug.clone(),
            title: "Blog Article".into(),
            content: SafeString::new("Blog article body"),
            published: true,
            license: "CC-BY-SA".into(),
            creation_date: None,
            ap_url: String::new(),
            subtitle: String::new(),
            source: "Blog article body".into(),
            cover_id: None,
            organization_id: None,
        },
    )
    .expect("publish blog article");
    let note = Note::insert(
        &conn,
        &blog,
        &author,
        "Blog note body".into(),
        None,
        None,
        None,
    )
    .expect("publish blog note");
    request::<App, _, _>({
        let actor_id = actor_id.clone();
        let slug = slug.clone();
        let note_path = format!("/~/{actor_id}/log/{}/", note.id);
        |request, _ctx| async move {
            let article = request.get(&format!("/~/{actor_id}/{slug}/")).await;
            article.assert_status_ok();
            let article_body: serde_json::Value = serde_json::from_str(&article.text()).unwrap();
            assert_eq!(article_body["type"], "Article");
            assert_eq!(article_body["name"], "Blog Article");

            let note = request.get(&note_path).await;
            note.assert_status_ok();
            let note_body: serde_json::Value = serde_json::from_str(&note.text()).unwrap();
            assert_eq!(note_body["type"], "Note");
            assert_eq!(note_body["content"], "Blog note body");
        }
    })
    .await;
}

#[tokio::test]
async fn loco_does_not_serve_inherited_login_html() {
    let _serial = serial_test();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request.get("/login").await;
        assert_eq!(
            response.status_code(),
            404,
            "GUI login is out of this increment once Rocket is gone"
        );
    })
    .await;
}

struct TestSigner {
    key_id: String,
    public_key: String,
    private_key: String,
}

impl TestSigner {
    fn generate(key_id: String) -> Self {
        let (public_key, private_key) = gen_keypair();
        Self {
            key_id,
            public_key: String::from_utf8(public_key).expect("public key"),
            private_key: String::from_utf8(private_key).expect("private key"),
        }
    }
}

impl Signer for TestSigner {
    fn get_key_id(&self) -> String {
        self.key_id.clone()
    }

    fn sign(&self, to_sign: &str) -> presence_common::activity_pub::sign::Result<Vec<u8>> {
        let key = PKey::from_rsa(
            Rsa::private_key_from_pem(self.private_key.as_ref()).expect("private key"),
        )
        .expect("private key");
        let mut signer = openssl::sign::Signer::new(MessageDigest::sha256(), &key)
            .expect("signer");
        signer.update(to_sign.as_bytes()).expect("sign update");
        signer
            .sign_to_vec()
            .map_err(|_| presence_common::activity_pub::sign::Error())
    }

    fn verify(
        &self,
        data: &str,
        signature: &[u8],
    ) -> presence_common::activity_pub::sign::Result<bool> {
        let key =
            PKey::from_rsa(Rsa::public_key_from_pem(self.public_key.as_ref()).expect("public key"))
                .expect("public key");
        let mut verifier = Verifier::new(MessageDigest::sha256(), &key).expect("verifier");
        verifier.update(data.as_bytes()).expect("verify update");
        verifier
            .verify(signature)
            .map_err(|_| presence_common::activity_pub::sign::Error())
    }
}

struct RemoteApplication {
    actor_id: String,
    signer: TestSigner,
    received: Arc<Mutex<Vec<serde_json::Value>>>,
}

impl RemoteApplication {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.2:0").expect("remote Application bind");
        listener
            .set_nonblocking(false)
            .expect("remote Application blocking");
        let addr = listener.local_addr().expect("remote Application addr");
        let name = format!("f{}", &random_hex()[..12]);
        let actor_id = format!("http://{addr}/a/{name}/");
        let inbox_url = format!("http://{addr}/a/{name}/inbox");
        let outbox_url = format!("http://{addr}/a/{name}/outbox");
        let signer = TestSigner::generate(format!("{actor_id}#main-key"));
        let received = Arc::new(Mutex::new(Vec::new()));
        let actor_doc = serde_json::json!({
            "@context": "https://www.w3.org/ns/activitystreams",
            "type": "Application",
            "id": actor_id,
            "preferredUsername": name,
            "inbox": inbox_url,
            "outbox": outbox_url,
            "publicKey": {
                "id": format!("{actor_id}#main-key"),
                "owner": actor_id,
                "publicKeyPem": signer.public_key,
            }
        })
        .to_string();
        let received_clone = received.clone();
        let actor_path = format!("/a/{name}");
        let inbox_path = format!("/a/{name}/inbox");
        thread::spawn(move || {
            for incoming in listener.incoming() {
                let Ok(stream) = incoming else { continue };
                let _ = handle_remote_connection(
                    stream,
                    &actor_path,
                    &inbox_path,
                    &actor_doc,
                    &received_clone,
                );
            }
        });
        Self {
            actor_id,
            signer,
            received,
        }
    }

    fn accepted_follow(&self) -> bool {
        self.received
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .iter()
            .any(|activity| activity["type"] == "Accept")
    }

    fn received(&self) -> Vec<serde_json::Value> {
        self.received
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }
}

fn handle_remote_connection(
    mut stream: TcpStream,
    actor_path: &str,
    inbox_path: &str,
    actor_doc: &str,
    received: &Arc<Mutex<Vec<serde_json::Value>>>,
) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut buf = Vec::new();
    let mut chunk = [0; 1024];
    loop {
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf.windows(4).any(|window| window == b"\r\n\r\n") {
            break;
        }
    }
    let header_end = buf
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .map(|idx| idx + 4)
        .unwrap_or(buf.len());
    let headers = String::from_utf8_lossy(&buf[..header_end]).into_owned();
    let mut lines = headers.lines();
    let request_line = lines.next().unwrap_or("");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let path = parts.next().unwrap_or("").to_string();
    let content_length = lines
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            if name.eq_ignore_ascii_case("content-length") {
                value.trim().parse::<usize>().ok()
            } else {
                None
            }
        })
        .unwrap_or(0);
    while buf.len() < header_end + content_length {
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
    }
    let body = String::from_utf8_lossy(
        &buf[header_end..header_end + content_length.min(buf.len().saturating_sub(header_end))],
    )
    .into_owned();
    let path = path.split('?').next().unwrap_or(&path).to_string();
    if method == "GET" && (path == actor_path || path == format!("{actor_path}/")) {
        write_http(&mut stream, 200, "application/activity+json", actor_doc)?;
    } else if method == "POST" && (path == inbox_path || path == format!("{inbox_path}/")) {
        if let Ok(activity) = serde_json::from_str::<serde_json::Value>(&body) {
            received
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .push(activity);
        }
        write_http(&mut stream, 200, "text/plain", "")?;
    } else {
        write_http(&mut stream, 404, "text/plain", "not found")?;
    }
    Ok(())
}

fn write_http(stream: &mut TcpStream, status: u16, content_type: &str, body: &str) -> std::io::Result<()> {
    let reason = if status == 200 { "OK" } else { "Not Found" };
    write!(
        stream,
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )?;
    stream.flush()
}

fn local_application_id(actor_id: &str) -> String {
    let conn = db();
    Application::find_by_fqn(&conn, actor_id)
        .expect("local Application")
        .ap_url
}

fn follow_activity(follower: &RemoteApplication, target_id: &str) -> String {
    serde_json::json!({
        "@context": "https://www.w3.org/ns/activitystreams",
        "id": format!("{}#follow/{}", follower.actor_id, random_hex()),
        "type": "Follow",
        "actor": follower.actor_id,
        "object": target_id,
    })
    .to_string()
}

fn signed_follow_headers(
    follower: &RemoteApplication,
    path: &str,
    body: &str,
) -> Vec<(String, String)> {
    let date: DateTime<Utc> = SystemTime::now().into();
    let date = format!("{}", date.format("%a, %d %b %Y %T GMT"));
    let digest_header = Digest::digest(body)
        .to_str()
        .expect("Digest header")
        .to_string();
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::HOST,
        CONFIG.base_url.parse().expect("Host header"),
    );
    headers.insert(
        reqwest::header::DATE,
        date.parse().expect("Date header"),
    );
    headers.insert(
        "Digest",
        digest_header.parse().expect("Digest header"),
    );
    let signature = signature(&follower.signer, &headers, ("post", path, None))
        .expect("Follow signature")
        .to_str()
        .expect("Signature header")
        .to_string();
    vec![
        ("Host".into(), CONFIG.base_url.clone()),
        ("Date".into(), date),
        ("Digest".into(), digest_header),
        ("Signature".into(), signature),
    ]
}

#[tokio::test]
async fn authorized_application_follow_is_accepted_and_recorded() {
    let _serial = serial_test();
    let actor_id = seed_application();
    let follower = RemoteApplication::start();
    run_prs(&[
        "applications",
        "authorize",
        "-n",
        &actor_id,
        "--follower",
        &follower.actor_id,
    ]);
    let target_id = local_application_id(&actor_id);
    let body = follow_activity(&follower, &target_id);
    let path = format!("/a/{actor_id}/inbox");
    let headers = signed_follow_headers(&follower, &path, &body);
    request::<App, _, _>({
        let actor_id = actor_id.clone();
        let follower_id = follower.actor_id.clone();
        |request, _ctx| async move {
            let mut post = request
                .post(&path)
                .content_type("application/activity+json")
                .text(&body);
            for (name, value) in headers {
                post = post.add_header(name, value);
            }
            let response = post.await;
            response.assert_status_ok();
            assert!(
                response.text().is_empty(),
                "authorized Follow is accepted as inbox delivery: {}",
                response.text()
            );

            let followers = request
                .get(&format!("/a/{actor_id}/followers"))
                .add_header("Accept", AP_ACCEPT)
                .await;
            followers.assert_status_ok();
            let followers_body: serde_json::Value =
                serde_json::from_str(&followers.text()).unwrap();
            assert_eq!(followers_body["type"], "OrderedCollection");
            assert!(
                json_contains_id(&followers_body, &follower_id),
                "authorized follower is recorded"
            );
        }
    })
    .await;
    assert!(
        follower.accepted_follow(),
        "authorized Follow is auto-Accepted at the follower inbox"
    );
    let conn = db();
    Instance::find_by_domain(&conn, "127.0.0.2").expect("remote instance of the follower");
}

#[tokio::test]
async fn unauthorized_application_follow_is_refused() {
    let _serial = serial_test();
    let actor_id = seed_application();
    let follower = RemoteApplication::start();
    let target_id = local_application_id(&actor_id);
    let body = follow_activity(&follower, &target_id);
    let path = format!("/a/{actor_id}/inbox");
    let headers = signed_follow_headers(&follower, &path, &body);
    request::<App, _, _>({
        let actor_id = actor_id.clone();
        let follower_id = follower.actor_id.clone();
        |request, _ctx| async move {
            let mut post = request
                .post(&path)
                .content_type("application/activity+json")
                .text(&body);
            for (name, value) in headers {
                post = post.add_header(name, value);
            }
            let response = post.await;
            response.assert_status_ok();

            let followers = request
                .get(&format!("/a/{actor_id}/followers"))
                .add_header("Accept", AP_ACCEPT)
                .await;
            followers.assert_status_ok();
            let followers_body: serde_json::Value =
                serde_json::from_str(&followers.text()).unwrap();
            assert!(
                !json_contains_id(&followers_body, &follower_id),
                "unauthorized follower is not recorded"
            );
        }
    })
    .await;
    assert!(
        !follower.accepted_follow(),
        "unauthorized Follow is not Accepted"
    );
}

#[tokio::test]
async fn application_inbox_rejects_follow_with_invalid_signature() {
    let _serial = serial_test();
    let actor_id = seed_application();
    let follower = RemoteApplication::start();
    run_prs(&[
        "applications",
        "authorize",
        "-n",
        &actor_id,
        "--follower",
        &follower.actor_id,
    ]);
    let target_id = local_application_id(&actor_id);
    let body = follow_activity(&follower, &target_id);
    let path = format!("/a/{actor_id}/inbox");
    let mut headers = signed_follow_headers(&follower, &path, &body);
    if let Some((_, signature)) = headers.iter_mut().find(|(name, _)| name == "Signature") {
        signature.push_str("tampered");
    }
    request::<App, _, _>({
        let actor_id = actor_id.clone();
        let follower_id = follower.actor_id.clone();
        |request, _ctx| async move {
            let mut post = request
                .post(&path)
                .content_type("application/activity+json")
                .text(&body);
            for (name, value) in headers {
                post = post.add_header(name, value);
            }
            let response = post.await;
            response.assert_status_bad_request();
            assert!(response.text().contains("Invalid signature"));

            let followers = request
                .get(&format!("/a/{actor_id}/followers"))
                .add_header("Accept", AP_ACCEPT)
                .await;
            followers.assert_status_ok();
            let followers_body: serde_json::Value =
                serde_json::from_str(&followers.text()).unwrap();
            assert!(
                !json_contains_id(&followers_body, &follower_id),
                "Follow with an invalid signature is not recorded"
            );
        }
    })
    .await;
}

#[tokio::test]
async fn application_inbox_rejects_activity_without_actor() {
    let _serial = serial_test();
    let actor_id = seed_application();
    request::<App, _, _>({
        let actor_id = actor_id.clone();
        |request, _ctx| async move {
            let missing = request
                .post(&format!("/a/{actor_id}/inbox"))
                .content_type("application/activity+json")
                .text("{}")
                .await;
            missing.assert_status_bad_request();
            assert!(missing.text().contains("Missing actor id"));
        }
    })
    .await;
}

#[tokio::test]
async fn application_inbox_refuses_follow_of_another_application() {
    let _serial = serial_test();
    let inbox_actor = seed_application();
    let followed_actor = seed_application();
    let follower = RemoteApplication::start();
    run_prs(&[
        "applications",
        "authorize",
        "-n",
        &followed_actor,
        "--follower",
        &follower.actor_id,
    ]);
    let target_id = local_application_id(&followed_actor);
    let body = follow_activity(&follower, &target_id);
    let path = format!("/a/{inbox_actor}/inbox");
    let headers = signed_follow_headers(&follower, &path, &body);
    request::<App, _, _>({
        let followed_actor = followed_actor.clone();
        let follower_id = follower.actor_id.clone();
        |request, _ctx| async move {
            let mut post = request
                .post(&path)
                .content_type("application/activity+json")
                .text(&body);
            for (name, value) in headers {
                post = post.add_header(name, value);
            }
            let response = post.await;
            response.assert_status_bad_request();

            let followers = request
                .get(&format!("/a/{followed_actor}/followers"))
                .add_header("Accept", AP_ACCEPT)
                .await;
            followers.assert_status_ok();
            let followers_body: serde_json::Value =
                serde_json::from_str(&followers.text()).unwrap();
            assert!(
                !json_contains_id(&followers_body, &follower_id),
                "Follow of another Application is not recorded"
            );
        }
    })
    .await;
    assert!(
        !follower.accepted_follow(),
        "Follow of another Application is not Accepted"
    );
}

fn activity_object_id(activity: &serde_json::Value) -> Option<&str> {
    activity["object"]
        .as_str()
        .or_else(|| activity["object"]["id"].as_str())
}

fn received_activity<'a>(
    received: &'a [serde_json::Value],
    activity_type: &str,
    object_id: &str,
) -> Option<&'a serde_json::Value> {
    received.iter().find(|activity| {
        activity["type"] == activity_type
            && activity_object_id(activity)
                .is_some_and(|id| id.trim_end_matches('/') == object_id.trim_end_matches('/'))
    })
}

async fn authorize_and_follow(actor_id: &str, follower: &RemoteApplication) {
    run_prs(&[
        "applications",
        "authorize",
        "-n",
        actor_id,
        "--follower",
        &follower.actor_id,
    ]);
    let target_id = local_application_id(actor_id);
    let body = follow_activity(follower, &target_id);
    let path = format!("/a/{actor_id}/inbox");
    let headers = signed_follow_headers(follower, &path, &body);
    request::<App, _, _>({
        let path = path.clone();
        |request, _ctx| async move {
            let mut post = request
                .post(&path)
                .content_type("application/activity+json")
                .text(&body);
            for (name, value) in headers {
                post = post.add_header(name, value);
            }
            let response = post.await;
            response.assert_status_ok();
        }
    })
    .await;
    assert!(
        follower.accepted_follow(),
        "authorized Follow is auto-Accepted before publication delivery"
    );
}

#[tokio::test]
async fn publishing_an_application_article_delivers_create_to_the_follower_inbox() {
    let _serial = serial_test();
    let actor_id = seed_application();
    let follower = RemoteApplication::start();
    authorize_and_follow(&actor_id, &follower).await;
    let slug = format!("delivered-{}", &random_hex()[..8]);
    let stdout = run_prs(&[
        "applications",
        "article",
        "-n",
        &actor_id,
        "-t",
        "Delivered Article",
        "-c",
        "Article delivered to the follower",
        "--slug",
        &slug,
    ]);
    let article_url = stdout
        .lines()
        .find_map(|line| line.strip_prefix("Published article "))
        .expect("prs prints the published article URL")
        .to_string();
    let received = follower.received();
    let create = received_activity(&received, "Create", &article_url).unwrap_or_else(|| {
        panic!(
            "Create of an Application article is POSTed to the follower inbox: {:?}",
            received
        )
    });
    assert_eq!(
        create["object"]["type"], "Article",
        "delivered Create carries the Application Article"
    );
    assert!(
        create["actor"]
            .as_str()
            .is_some_and(|actor| actor.contains(&format!("/a/{actor_id}/"))),
        "Create actor is the Application: {}",
        create["actor"]
    );
}

#[tokio::test]
async fn publishing_an_application_note_delivers_create_to_the_follower_inbox() {
    let _serial = serial_test();
    let actor_id = seed_application();
    let follower = RemoteApplication::start();
    authorize_and_follow(&actor_id, &follower).await;
    let stdout = run_prs(&[
        "applications",
        "note",
        "-n",
        &actor_id,
        "-c",
        "Note delivered to the follower",
    ]);
    let note_url = stdout
        .lines()
        .find_map(|line| line.strip_prefix("Published note "))
        .expect("prs prints the published note URL")
        .to_string();
    let received = follower.received();
    let create = received_activity(&received, "Create", &note_url).unwrap_or_else(|| {
        panic!(
            "Create of an Application note is POSTed to the follower inbox: {:?}",
            received
        )
    });
    assert_eq!(
        create["object"]["type"], "Note",
        "delivered Create carries the Application Note"
    );
}

#[tokio::test]
async fn updating_an_application_article_or_note_delivers_update_to_the_follower_inbox() {
    let _serial = serial_test();
    let actor_id = seed_application();
    let follower = RemoteApplication::start();
    authorize_and_follow(&actor_id, &follower).await;
    let slug = format!("updated-{}", &random_hex()[..8]);
    let article_stdout = run_prs(&[
        "applications",
        "article",
        "-n",
        &actor_id,
        "-t",
        "Original Title",
        "-c",
        "Original article body",
        "--slug",
        &slug,
    ]);
    let article_url = article_stdout
        .lines()
        .find_map(|line| line.strip_prefix("Published article "))
        .expect("prs prints the published article URL")
        .to_string();
    let note_stdout = run_prs(&[
        "applications",
        "note",
        "-n",
        &actor_id,
        "-c",
        "Original note body",
    ]);
    let note_url = note_stdout
        .lines()
        .find_map(|line| line.strip_prefix("Published note "))
        .expect("prs prints the published note URL")
        .to_string();
    let note_id = note_url
        .rsplit('/')
        .find(|part| !part.is_empty())
        .expect("note id")
        .to_string();
    run_prs(&[
        "applications",
        "update",
        "-n",
        &actor_id,
        "--slug",
        &slug,
        "-t",
        "Updated Title",
        "-c",
        "Updated article body",
    ]);
    run_prs(&[
        "applications",
        "update",
        "-n",
        &actor_id,
        "--note",
        &note_id,
        "-c",
        "Updated note body",
    ]);
    let received = follower.received();
    let article_update = received_activity(&received, "Update", &article_url).unwrap_or_else(|| {
        panic!(
            "Update of an Application article is POSTed to the follower inbox: {:?}",
            received
        )
    });
    assert!(
        article_update["object"]["content"]
            .as_str()
            .is_some_and(|content| content.contains("Updated article body")),
        "delivered Update carries the changed article"
    );
    let note_update = received_activity(&received, "Update", &note_url).unwrap_or_else(|| {
        panic!(
            "Update of an Application note is POSTed to the follower inbox: {:?}",
            received
        )
    });
    assert!(
        note_update["object"]["content"]
            .as_str()
            .is_some_and(|content| content.contains("Updated note body")),
        "delivered Update carries the changed note"
    );
}

#[tokio::test]
async fn deleting_an_application_article_or_note_delivers_delete_to_the_follower_inbox() {
    let _serial = serial_test();
    let actor_id = seed_application();
    let follower = RemoteApplication::start();
    authorize_and_follow(&actor_id, &follower).await;
    let slug = format!("deleted-{}", &random_hex()[..8]);
    let article_stdout = run_prs(&[
        "applications",
        "article",
        "-n",
        &actor_id,
        "-t",
        "Doomed Article",
        "-c",
        "This article will be deleted",
        "--slug",
        &slug,
    ]);
    let article_url = article_stdout
        .lines()
        .find_map(|line| line.strip_prefix("Published article "))
        .expect("prs prints the published article URL")
        .to_string();
    let note_stdout = run_prs(&[
        "applications",
        "note",
        "-n",
        &actor_id,
        "-c",
        "This note will be deleted",
    ]);
    let note_url = note_stdout
        .lines()
        .find_map(|line| line.strip_prefix("Published note "))
        .expect("prs prints the published note URL")
        .to_string();
    let note_id = note_url
        .rsplit('/')
        .find(|part| !part.is_empty())
        .expect("note id")
        .to_string();
    run_prs(&[
        "applications",
        "delete",
        "-n",
        &actor_id,
        "--slug",
        &slug,
    ]);
    run_prs(&[
        "applications",
        "delete",
        "-n",
        &actor_id,
        "--note",
        &note_id,
    ]);
    let received = follower.received();
    received_activity(&received, "Delete", &article_url).unwrap_or_else(|| {
        panic!(
            "Delete of an Application article is POSTed to the follower inbox: {:?}",
            received
        )
    });
    received_activity(&received, "Delete", &note_url).unwrap_or_else(|| {
        panic!(
            "Delete of an Application note is POSTed to the follower inbox: {:?}",
            received
        )
    });
}

#[tokio::test]
async fn application_delivery_targets_the_recorded_authorized_follower() {
    let _serial = serial_test();
    let actor_id = seed_application();
    let follower = RemoteApplication::start();
    let stranger = RemoteApplication::start();
    authorize_and_follow(&actor_id, &follower).await;
    run_prs(&[
        "applications",
        "authorize",
        "-n",
        &actor_id,
        "--follower",
        &stranger.actor_id,
    ]);
    let slug = format!("targeted-{}", &random_hex()[..8]);
    let stdout = run_prs(&[
        "applications",
        "article",
        "-n",
        &actor_id,
        "-t",
        "Targeted Article",
        "-c",
        "Only the recorded follower should receive this",
        "--slug",
        &slug,
    ]);
    let article_url = stdout
        .lines()
        .find_map(|line| line.strip_prefix("Published article "))
        .expect("prs prints the published article URL")
        .to_string();
    let follower_received = follower.received();
    received_activity(&follower_received, "Create", &article_url).unwrap_or_else(|| {
        panic!(
            "recorded authorized follower receives Create: {:?}",
            follower_received
        )
    });
    let stranger_received = stranger.received();
    assert!(
        received_activity(&stranger_received, "Create", &article_url).is_none(),
        "delivery does not target an actor that has not Followed: {:?}",
        stranger_received
    );
}
