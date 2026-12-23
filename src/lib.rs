#![allow(clippy::too_many_arguments)]

#[macro_use]
extern crate gettext_macros;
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
mod inbox;
mod mail;
mod loco_routes;
mod well_known;

compile_i18n!();

struct PresenceRuntime {
    dbpool: DbPool,
    _workpool: Arc<ScheduledThreadPool>,
    _searcher: Arc<UnmanagedSearcher>,
    _mail: Arc<Mutex<mail::Mailer>>,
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
        if mail.is_none() {
            warn!("Warning: the email server is not configured (or not completely).");
            warn!("Please refer to the documentation to see how to configure it.");
        }

        PresenceRuntime {
            dbpool,
            _workpool: Arc::new(workpool),
            _searcher: searcher,
            _mail: Arc::new(Mutex::new(mail)),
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
