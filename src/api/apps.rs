use rocket::serde::json::Json;

use crate::api::Api;
use presence_api::apps::NewAppData;
use presence_common::utils::random_hex;
use presence_models::{apps::*, db_conn::DbConn};

#[post("/apps", data = "<data>")]
pub fn create(conn: DbConn, data: Json<NewAppData>) -> Api<App> {
    let client_id = random_hex();
    let client_secret = random_hex();
    let app = App::insert(
        &conn,
        NewApp {
            name: data.name.clone(),
            client_id,
            client_secret,
            redirect_uri: data.redirect_uri.clone(),
            website: data.website.clone(),
        },
    )?;

    Ok(Json(app))
}
