use diesel::Connection;
use loco_rs::testing::prelude::*;
use presence::app::App;
use presence_common::utils::random_hex;
use std::sync::{Mutex, MutexGuard};
use presence_models::{
    applications::Application,
    blogs::{Blog, NewBlog},
    instance::Instance,
    organizations::Organization,
    users::{NewUser, Role},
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
