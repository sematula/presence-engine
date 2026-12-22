use presence_common::activity_pub::{
    inbox::FromId,
    request::Digest,
    sign::{verify_http_headers, Signable},
};
use presence_models::{
    db_conn::DbConn, headers::Headers, inbox::inbox, instance::Instance, users::User, Error, CONFIG,
};
use rocket::{
    data::{self, Data, FromData, ToByteUnit},
    http::Status,
    request::Request,
    response::status,
    serde::json::{Error as JsonError, Json},
};
use serde::Deserialize;
use tracing::warn;

pub fn handle_incoming(
    conn: DbConn,
    data: SignedJson<serde_json::Value>,
    headers: Headers<'_>,
) -> Result<String, status::BadRequest<&'static str>> {
    let act = data.1.into_inner();
    let sig = data.0;

    let activity = act.clone();
    let actor_id = activity["actor"]
        .as_str()
        .or_else(|| activity["actor"]["id"].as_str())
        .ok_or(status::BadRequest("Missing actor id for activity"))?;

    let actor = User::from_id(&conn, actor_id, None, CONFIG.proxy())
        .expect("instance::shared_inbox: user error");
    if !verify_http_headers(&actor, &headers.0, &sig).is_secure() && !act.clone().verify(&actor) {
        // maybe we just know an old key?
        actor
            .refetch(&conn)
            .and_then(|_| User::get(&conn, actor.id))
            .and_then(|u| {
                if verify_http_headers(&u, &headers.0, &sig).is_secure() || act.clone().verify(&u) {
                    Ok(())
                } else {
                    Err(Error::Signature)
                }
            })
            .map_err(|_| {
                warn!(
                    "Rejected invalid activity supposedly from {}, with headers {:?}",
                    actor.username, headers.0
                );
                status::BadRequest("Invalid signature")
            })?;
    }

    if Instance::is_blocked(&conn, actor_id)
        .map_err(|_| status::BadRequest("Can't tell if instance is blocked"))?
    {
        return Ok(String::new());
    }

    Ok(match inbox(&conn, act) {
        Ok(_) => String::new(),
        Err(e) => {
            warn!("Shared inbox error: {:?}", e);
            format!("Error: {:?}", e)
        }
    })
}

const JSON_LIMIT: u64 = 1 << 20;

pub struct SignedJson<T>(pub Digest, pub Json<T>);

#[rocket::async_trait]
impl<'r, T: Deserialize<'r>> FromData<'r> for SignedJson<T> {
    type Error = JsonError<'r>;

    async fn from_data(req: &'r Request<'_>, data: Data<'r>) -> data::Outcome<'r, Self> {
        let size_limit = req.limits().get("json").unwrap_or(JSON_LIMIT.bytes());
        let string = match data.open(size_limit).into_string().await {
            Ok(s) if s.is_complete() => s.into_inner(),
            Ok(_) => {
                return data::Outcome::Error((
                    Status::PayloadTooLarge,
                    JsonError::Io(std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        "JSON payload exceeded limit",
                    )),
                ))
            }
            Err(e) => return data::Outcome::Error((Status::BadRequest, JsonError::Io(e))),
        };
        let cached = req.local_cache(|| string);
        match serde_json::from_str::<T>(cached) {
            Ok(v) => data::Outcome::Success(SignedJson(Digest::from_body(cached), Json(v))),
            Err(e) => {
                if e.is_data() {
                    data::Outcome::Error((Status::UnprocessableEntity, JsonError::Parse(cached, e)))
                } else {
                    data::Outcome::Error((Status::BadRequest, JsonError::Parse(cached, e)))
                }
            }
        }
    }
}
