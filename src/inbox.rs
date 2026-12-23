use presence_common::activity_pub::{
    inbox::FromId,
    request::Digest,
    sign::{verify_http_headers, Signable},
};
use presence_models::{
    db_conn::DbConn, headers::Headers, inbox::inbox, instance::Instance, users::User, Error, CONFIG,
};
use tracing::warn;

pub fn handle_incoming(
    conn: DbConn,
    activity: serde_json::Value,
    digest: Digest,
    headers: Headers,
) -> Result<String, &'static str> {
    let actor_id = activity["actor"]
        .as_str()
        .or_else(|| activity["actor"]["id"].as_str())
        .ok_or("Missing actor id for activity")?;

    let actor = User::from_id(&conn, actor_id, None, CONFIG.proxy()).map_err(|_| "Unknown actor")?;
    if !verify_http_headers(&actor, &headers.0, &digest).is_secure() && !activity.clone().verify(&actor)
    {
        actor
            .refetch(&conn)
            .and_then(|_| User::get(&conn, actor.id))
            .and_then(|u| {
                if verify_http_headers(&u, &headers.0, &digest).is_secure()
                    || activity.clone().verify(&u)
                {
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
                "Invalid signature"
            })?;
    }

    if Instance::is_blocked(&conn, actor_id).map_err(|_| "Can't tell if instance is blocked")? {
        return Ok(String::new());
    }

    Ok(match inbox(&conn, activity) {
        Ok(_) => String::new(),
        Err(e) => {
            warn!("Shared inbox error: {:?}", e);
            format!("Error: {:?}", e)
        }
    })
}
