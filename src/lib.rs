#![allow(clippy::too_many_arguments)]

#[macro_use]
extern crate gettext_macros;
#[macro_use]
extern crate rocket;
#[macro_use]
extern crate serde_json;

use diesel::r2d2::ConnectionManager;
use loco_rs::app::Hooks;
use presence_models::{
    db_conn::{DbPool, PragmaForeignKey},
    instance::Instance,
    migrations::IMPORTED_MIGRATIONS,
    remote_fetch_actor::RemoteFetchActor,
    search::{actor::SearchActor, Searcher as UnmanagedSearcher},
    Connection, CONFIG,
};
use crate::csrf::CsrfFairing;
use scheduled_thread_pool::ScheduledThreadPool;
use std::process::exit;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use tracing::warn;

init_i18n!(
    "presence", af, ar, bg, ca, cs, cy, da, de, el, en, eo, es, eu, fa, fi, fr, gl, he, hi, hr, hu,
    it, ja, ko, nb, nl, no, pl, pt, ro, ru, sat, si, sk, sl, sr, sv, tr, uk, vi, zh
);

pub mod app;
pub use rocket_bridge::set_rocket_proxy_enabled;
mod api;
mod rocket_bridge;
mod csrf;
mod inbox;
mod mail;
mod utils;
#[macro_use]
mod template_utils;
mod loco_routes;
mod routes;
#[macro_use]
extern crate shrinkwraprs;
#[cfg(feature = "test")]
pub mod test_routes;

include!(concat!(env!("OUT_DIR"), "/templates.rs"));

compile_i18n!();

struct PresenceRuntime {
    dbpool: DbPool,
    workpool: Arc<ScheduledThreadPool>,
    searcher: Arc<UnmanagedSearcher>,
    mail: Arc<Mutex<mail::Mailer>>,
}

static PRESENCE_RUNTIME: OnceLock<PresenceRuntime> = OnceLock::new();

pub fn load_environment() {
    match dotenv::dotenv() {
        Ok(path) => eprintln!("Configuration read from {}", path.display()),
        Err(ref e) if e.not_found() => eprintln!("no .env was found"),
        e => e.map(|_| ()).unwrap(),
    }
}

pub(crate) fn db_conn() -> Option<presence_models::db_conn::DbConn> {
    init_presence_runtime()
        .dbpool
        .get()
        .ok()
        .map(presence_models::db_conn::DbConn)
}

/// Connect Diesel to Yugabyte and start search, actors, and mail.
pub(crate) fn init_presence_runtime() -> &'static PresenceRuntime {
    PRESENCE_RUNTIME.get_or_init(|| {
        let _ = tracing_subscriber::fmt().try_init();
        let dbpool = init_pool().expect("main: database pool initialization error");
        if IMPORTED_MIGRATIONS
            .is_pending(&dbpool.get().unwrap())
            .unwrap_or(true)
        {
            panic!(
                r#"
It appear your database migration does not run the migration required
by this version of Presence. To fix this, you can run migrations via
this command:

    prs migration run

Then try to restart Presence.
"#
            )
        }
        let workpool = ScheduledThreadPool::with_name("worker {}", num_cpus::get());
        let searcher = Arc::new(UnmanagedSearcher::open_or_recreate(
            &CONFIG.search_index,
            &CONFIG.search_tokenizers,
        ));
        RemoteFetchActor::init(dbpool.clone());
        SearchActor::init(searcher.clone(), dbpool.clone());
        let commiter = searcher.clone();
        workpool.execute_with_fixed_delay(
            Duration::from_secs(5),
            Duration::from_secs(60 * 30),
            move || commiter.commit(),
        );

        let search_unlocker = searcher.clone();
        let _ = ctrlc::set_handler(move || {
            search_unlocker.commit();
            search_unlocker.drop_writer();
            exit(0);
        });

        let mail = mail::init();
        if mail.is_none() && CONFIG.rocket.as_ref().unwrap().profile.as_str() == "release" {
            warn!("Warning: the email server is not configured (or not completely).");
            warn!("Please refer to the documentation to see how to configure it.");
        }

        PresenceRuntime {
            dbpool,
            workpool: Arc::new(workpool),
            searcher,
            mail: Arc::new(Mutex::new(mail)),
        }
    })
}

/// Initializes a database pool.
fn init_pool() -> Option<DbPool> {
    let manager = ConnectionManager::<Connection>::new(CONFIG.database_url.as_str());
    let mut builder = DbPool::builder()
        .connection_customizer(Box::new(PragmaForeignKey))
        .min_idle(CONFIG.db_min_idle);
    if let Some(max_size) = CONFIG.db_max_size {
        builder = builder.max_size(max_size);
    };
    let pool = builder.build(manager).ok()?;
    let conn = pool.get().unwrap();
    Instance::cache_local(&conn);
    let _ = Instance::create_local_instance_user(&conn);
    Instance::cache_local_instance_user(&conn);
    let _ = presence_models::notes::Note::backfill_ap_urls(&conn);
    Some(pool)
}

pub fn init_rocket() -> rocket::Rocket<rocket::Build> {
    load_environment();
    build_rocket(CONFIG.rocket.clone().unwrap())
}

pub fn build_rocket(config: rocket::Config) -> rocket::Rocket<rocket::Build> {
    let runtime = init_presence_runtime();
    let dbpool = runtime.dbpool.clone();
    let workpool = runtime.workpool.clone();
    let searcher = runtime.searcher.clone();
    let mail = runtime.mail.clone();

    rocket::custom(config)
        .mount(
            "/",
            routes![
                routes::blogs::details,
                routes::blogs::activity_details,
                routes::blogs::outbox,
                routes::blogs::outbox_page,
                routes::blogs::new,
                routes::blogs::new_auth,
                routes::blogs::create,
                routes::blogs::delete,
                routes::blogs::edit,
                routes::blogs::update,
                routes::blogs::atom_feed,
                routes::comments::create,
                routes::comments::delete,
                routes::comments::activity_pub,
                routes::email_signups::create,
                routes::email_signups::created,
                routes::email_signups::show,
                routes::email_signups::signup,
                routes::instance::index,
                routes::instance::admin,
                routes::instance::admin_mod,
                routes::instance::admin_instances,
                routes::instance::admin_users,
                routes::instance::admin_search_users,
                routes::instance::admin_email_blocklist,
                routes::instance::add_email_blocklist,
                routes::instance::delete_email_blocklist,
                routes::instance::edit_users,
                routes::instance::toggle_block,
                routes::instance::update_settings,
                routes::instance::shared_inbox,
                routes::instance::interact,
                routes::instance::nodeinfo,
                routes::instance::about,
                routes::instance::privacy,
                routes::instance::web_manifest,
                routes::likes::create,
                routes::likes::create_auth,
                routes::notes::list,
                routes::notes::new,
                routes::notes::new_auth,
                routes::notes::create,
                routes::notes::details,
                routes::notes::activity_details,
                routes::notes::edit,
                routes::notes::edit_auth,
                routes::notes::update,
                routes::notes::delete,
                routes::organizations::details,
                routes::organizations::activity_details,
                routes::organizations::new,
                routes::organizations::new_auth,
                routes::organizations::create,
                routes::organizations::add_domain,
                routes::organizations::add_member,
                routes::medias::list,
                routes::medias::new,
                routes::medias::upload,
                routes::medias::details,
                routes::medias::delete,
                routes::medias::set_avatar,
                routes::notifications::notifications,
                routes::notifications::notifications_auth,
                routes::posts::details,
                routes::posts::activity_details,
                routes::posts::edit,
                routes::posts::update,
                routes::posts::new,
                routes::posts::new_auth,
                routes::posts::create,
                routes::posts::delete,
                routes::posts::remote_interact,
                routes::posts::remote_interact_post,
                routes::reshares::create,
                routes::reshares::create_auth,
                routes::search::search,
                routes::session::new,
                routes::session::create,
                routes::session::delete,
                routes::session::password_reset_request_form,
                routes::session::password_reset_request,
                routes::session::password_reset_form,
                routes::session::password_reset,
                routes::theme_files,
                routes::presence_static_files,
                routes::static_files,
                routes::presence_media_files,
                routes::tags::tag,
                routes::timelines::details,
                routes::timelines::new,
                routes::timelines::create,
                routes::timelines::edit,
                routes::timelines::update,
                routes::timelines::delete,
                routes::user::me,
                routes::user::details,
                routes::user::dashboard,
                routes::user::dashboard_auth,
                routes::user::followers,
                routes::user::followed,
                routes::user::edit,
                routes::user::edit_auth,
                routes::user::update,
                routes::user::delete,
                routes::user::follow,
                routes::user::follow_not_connected,
                routes::user::follow_auth,
                routes::user::activity_details,
                routes::user::outbox,
                routes::user::outbox_page,
                routes::user::inbox,
                routes::user::ap_followers,
                routes::user::new,
                routes::user::create,
                routes::user::atom_feed,
                routes::well_known::host_meta,
                routes::well_known::nodeinfo,
                routes::well_known::webfinger,
                routes::errors::csrf_violation
            ],
        )
        .mount(
            "/api/v1",
            routes![
                api::oauth,
                api::apps::create,
                api::posts::get,
                api::posts::list,
                api::posts::create,
                api::posts::delete,
            ],
        )
        .register(
            "/",
            catchers![
                routes::errors::not_found,
                routes::errors::unprocessable_entity,
                routes::errors::server_error
            ],
        )
        .manage(mail)
        .manage::<Arc<Mutex<Vec<routes::session::ResetRequest>>>>(Arc::new(Mutex::new(vec![])))
        .manage(dbpool)
        .manage(workpool)
        .manage(searcher)
        .manage(include_i18n!())
        .attach(CsrfFairing::new())
}

pub async fn run() -> loco_rs::Result<()> {
    load_environment();
    let environment = loco_rs::environment::resolve_from_env().into();
    let config = app::App::load_config(&environment).await?;
    let boot = app::App::boot(
        loco_rs::boot::StartMode::ServerOnly,
        &environment,
        config,
    )
    .await?;
    let serve_params = loco_rs::boot::ServeParams {
        port: boot.app_context.config.server.port,
        binding: boot.app_context.config.server.binding.clone(),
    };
    loco_rs::boot::start::<app::App>(boot, serve_params, false).await
}
