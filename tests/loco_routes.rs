use diesel::Connection;
use loco_rs::testing::prelude::*;
use presence::app::App;
use presence_common::utils::random_hex;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Mutex, MutexGuard};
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
