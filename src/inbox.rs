use presence_common::activity_pub::{
    inbox::FromId,
    request::Digest,
    sign::{verify_http_headers, Signable},
};
use presence_models::{
    applications::Application, db_conn::DbConn, headers::Headers, inbox::inbox, instance::Instance,
    users::User, Error, CONFIG,
};
use tracing::warn;

enum InboxActor {
    User(User),
    Application(Application),
}

impl InboxActor {
    fn verify_signature(
        &self,
        activity: &serde_json::Value,
        digest: &Digest,
        headers: &Headers,
    ) -> bool {
        match self {
            InboxActor::User(user) => {
                verify_http_headers(user, &headers.0, digest).is_secure()
                    || activity.clone().verify(user)
            }
            InboxActor::Application(application) => {
                verify_http_headers(application, &headers.0, digest).is_secure()
                    || activity.clone().verify(application)
            }
        }
    }

    fn refetch(self, conn: &DbConn) -> Result<Self, Error> {
        match self {
            InboxActor::User(user) => {
                user.refetch(conn)?;
                User::get(conn, user.id).map(InboxActor::User)
            }
            InboxActor::Application(application) => {
                application.refetch(conn).map(InboxActor::Application)
            }
        }
    }
}

fn resolve_actor(conn: &DbConn, actor_id: &str) -> Result<InboxActor, &'static str> {
    if let Ok(user) = User::from_id(conn, actor_id, None, CONFIG.proxy()) {
        return Ok(InboxActor::User(user));
    }
    Application::from_id(conn, actor_id, None, CONFIG.proxy())
        .map(InboxActor::Application)
        .map_err(|_| "Unknown actor")
}

fn activity_id(value: &serde_json::Value) -> Option<&str> {
    value.as_str().or_else(|| value["id"].as_str())
}

fn same_actor_id(left: &str, right: &str) -> bool {
    left.trim_end_matches('/') == right.trim_end_matches('/')
}

pub fn handle_incoming(
    conn: DbConn,
    activity: serde_json::Value,
    digest: Digest,
    headers: Headers,
    expected_follow_target: Option<&str>,
) -> Result<String, &'static str> {
    let actor_id = activity["actor"]
        .as_str()
        .or_else(|| activity["actor"]["id"].as_str())
        .ok_or("Missing actor id for activity")?;

    let actor = resolve_actor(&conn, actor_id)?;
    if !actor.verify_signature(&activity, &digest, &headers) {
        actor
            .refetch(&conn)
            .and_then(|actor| {
                if actor.verify_signature(&activity, &digest, &headers) {
                    Ok(())
                } else {
                    Err(Error::Signature)
                }
            })
            .map_err(|_| {
                warn!(
                    "Rejected invalid activity supposedly from {}, with headers {:?}",
                    actor_id, headers.0
                );
                "Invalid signature"
            })?;
    }

    if Instance::is_blocked(&conn, actor_id).map_err(|_| "Can't tell if instance is blocked")? {
        return Ok(String::new());
    }

    if let Some(target) = expected_follow_target {
        if activity["type"].as_str() == Some("Follow") {
            let object_id = activity_id(&activity["object"]).ok_or("Missing Follow object")?;
            if !same_actor_id(object_id, target) {
                return Err("Follow object is not this Application");
            }
        }
    }

    Ok(match inbox(&conn, activity) {
        Ok(_) => String::new(),
        Err(e) => {
            warn!("Shared inbox error: {:?}", e);
            format!("Error: {:?}", e)
        }
    })
}
