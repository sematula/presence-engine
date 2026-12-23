use diesel::Connection;
use loco_rs::testing::prelude::*;
use presence::app::App;
use presence_common::utils::random_hex;
use std::sync::{Mutex, MutexGuard};
use presence_models::{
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

struct ProxyGuard {
    _serial: MutexGuard<'static, ()>,
}

impl ProxyGuard {
    fn disable() -> Self {
        let serial = serial_test();
        presence::set_rocket_proxy_enabled(false);
        Self { _serial: serial }
    }
}

impl Drop for ProxyGuard {
    fn drop(&mut self) {
        presence::set_rocket_proxy_enabled(true);
    }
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

const AP_ACCEPT: &str = "application/activity+json";

#[tokio::test]
async fn loco_serves_person_actor_document() {
    let _proxy = ProxyGuard::disable();
    let username = seed_person();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request
            .get(&format!("/@/{username}"))
            .add_header("Accept", AP_ACCEPT)
            .await;
        response.assert_status_ok();
        assert_eq!(response.content_type(), "application/activity+json");
        let body: serde_json::Value = serde_json::from_str(&response.text()).unwrap();
        assert_eq!(body["type"], "Person");
        assert_eq!(body["preferredUsername"], username);
    })
    .await;
}

#[tokio::test]
async fn loco_serves_blog_actor_document() {
    let _proxy = ProxyGuard::disable();
    let actor_id = seed_blog();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request
            .get(&format!("/~/{actor_id}"))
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
    let _proxy = ProxyGuard::disable();
    let actor_id = seed_organization();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request
            .get(&format!("/o/{actor_id}"))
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
async fn loco_serves_person_outbox() {
    let _proxy = ProxyGuard::disable();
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
    let _proxy = ProxyGuard::disable();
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
async fn loco_serves_person_webfinger() {
    let _proxy = ProxyGuard::disable();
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
    let _proxy = ProxyGuard::disable();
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
    let _proxy = ProxyGuard::disable();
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
async fn loco_person_html_still_renders() {
    let _serial = serial_test();
    let username = seed_person();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request.get(&format!("/@/{username}")).await;
        response.assert_status_ok();
        assert!(
            response.content_type().contains("text/html"),
            "Person HTML content type was {}",
            response.content_type()
        );
        let body = response.text();
        assert!(
            body.contains(&username),
            "Person HTML should still render for {username}"
        );
    })
    .await;
}

#[tokio::test]
async fn loco_login_cookie_and_csrf_form_still_work() {
    let _serial = serial_test();
    let username = seed_person();
    let config = RequestConfigBuilder::new().save_cookies(true).build();
    request_with_config::<App, _, _>(config, |request, _ctx| async move {
        let login_page = request.get("/login").await;
        login_page.assert_status_ok();
        let html = login_page.text();
        assert!(
            html.contains("name=\"csrf-token\""),
            "login form should include a CSRF token"
        );
        let token = csrf_token(&html);

        request
            .post("/login")
            .form(&serde_json::json!({
                "email_or_name": username,
                "password": "change-me"
            }))
            .await;
        let anonymous_dashboard = request.get("/dashboard").await;
        assert!(
            !anonymous_dashboard.text().contains("Your Dashboard"),
            "login without a CSRF token must not start a session"
        );

        let logged_in = request
            .post("/login")
            .form(&serde_json::json!({
                "email_or_name": username,
                "password": "change-me",
                "csrf-token": token
            }))
            .await;
        assert!(
            logged_in.status_code().is_redirection(),
            "login should redirect after setting the session cookie, status {}",
            logged_in.status_code()
        );
        let dashboard = request.get("/dashboard").await;
        dashboard.assert_status_ok();
        assert!(
            dashboard.text().contains("Your Dashboard"),
            "login with CSRF token should start a session"
        );
    })
    .await;
}

fn csrf_token(html: &str) -> String {
    let marker = "name=\"csrf-token\" value=\"";
    let start = html.find(marker).expect("csrf token in form") + marker.len();
    html[start..]
        .split('"')
        .next()
        .expect("csrf token value")
        .to_string()
}
