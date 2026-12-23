use diesel::{Connection, RunQueryDsl};
use loco_rs::testing::prelude::*;
use presence::app::App;
use serde_json::json;

#[tokio::test]
async fn loco_ping_returns_ok() {
    request::<App, _, _>(|request, _ctx| async move {
        let response = request.get("/_ping").await;
        response.assert_status_ok();
        response.assert_json(&json!({ "ok": true }));
    })
    .await;
}

#[tokio::test]
async fn loco_health_returns_ok() {
    request::<App, _, _>(|request, _ctx| async move {
        let response = request.get("/_health").await;
        response.assert_status_ok();
        response.assert_json(&json!({ "ok": true }));
    })
    .await;
}

#[tokio::test]
async fn loco_readiness_returns_ok() {
    request::<App, _, _>(|request, _ctx| async move {
        let response = request.get("/_readiness").await;
        response.assert_status_ok();
        response.assert_json(&json!({ "ok": true }));
    })
    .await;
}

#[tokio::test]
async fn loco_boot_keeps_listen_port_and_base_url() {
    request::<App, _, _>(|_request, ctx| async move {
        assert_eq!(ctx.config.server.port, 7878);
        assert_eq!(ctx.config.server.host, presence_models::CONFIG.base_url);
        assert_eq!(
            presence_models::CONFIG.rocket.as_ref().unwrap().port,
            7878
        );
        assert!(!presence_models::CONFIG.media_directory.is_empty());
        assert!(!presence_models::CONFIG.search_index.is_empty());
        let mail_configured = std::env::var("MAIL_SERVER").is_ok()
            && std::env::var("MAIL_USER").is_ok()
            && std::env::var("MAIL_PASSWORD").is_ok();
        assert_eq!(presence_models::CONFIG.mail.is_some(), mail_configured);
    })
    .await;
}

#[tokio::test]
async fn loco_boot_connects_diesel_to_yugabyte() {
    let boot = boot_test::<App>().await.expect("Loco boot");
    let conn = presence_models::Connection::establish(
        presence_models::CONFIG.database_url.as_str(),
    )
    .expect("Diesel connects to Yugabyte YSQL");
    diesel::sql_query("SELECT 1")
        .execute(&conn)
        .expect("Yugabyte YSQL accepts a Diesel query");
    assert!(boot.router.is_some());
}

#[tokio::test]
async fn loco_proxies_existing_rocket_nodeinfo() {
    request::<App, _, _>(|request, _ctx| async move {
        let response = request.get("/.well-known/nodeinfo").await;
        response.assert_status_ok();
        let body = response.text();
        assert!(body.contains("http://nodeinfo.diaspora.software/ns/schema/2.0"));
    })
    .await;
}

#[tokio::test]
async fn loco_proxy_accepts_bodies_larger_than_loco_default() {
    request::<App, _, _>(|request, _ctx| async move {
        let body = "x".repeat(3_000_000);
        let response = request.post("/medias/new").text(body).await;
        assert_ne!(response.status_code(), 413);
    })
    .await;
}

#[test]
fn rocket_still_serves_nodeinfo() {
    let rocket = presence::init_rocket();
    let client = rocket::local::blocking::Client::tracked(rocket).expect("Rocket client");
    let response = client.get("/.well-known/nodeinfo").dispatch();
    assert_eq!(response.status(), rocket::http::Status::Ok);
    let body = response.into_string().expect("nodeinfo body");
    assert!(body.contains("http://nodeinfo.diaspora.software/ns/schema/2.0"));
}
