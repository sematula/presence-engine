use crate::template_utils::{IntoContext, Ructe};
use presence_models::{db_conn::DbConn, Error, PresenceRocket};
use rocket::{
    http::Status,
    response::{self, Responder},
    Request,
};
use tracing::warn;

#[derive(Debug)]
pub struct ErrorPage(Error);

impl From<Error> for ErrorPage {
    fn from(err: Error) -> ErrorPage {
        ErrorPage(err)
    }
}

impl<'r, 'o: 'r> Responder<'r, 'o> for ErrorPage {
    fn respond_to(self, _req: &'r Request<'_>) -> response::Result<'o> {
        warn!("{:?}", self.0);

        match self.0 {
            Error::NotFound | Error::Unauthorized | Error::Db(diesel::result::Error::NotFound) => {
                Err(Status::NotFound)
            }
            _ => Err(Status::InternalServerError),
        }
    }
}

async fn error_context(req: &Request<'_>) -> Option<(DbConn, PresenceRocket)> {
    let conn = req.guard::<DbConn>().await.succeeded()?;
    let rockets = req.guard::<PresenceRocket>().await.succeeded()?;
    Some((conn, rockets))
}

#[catch(404)]
pub async fn not_found(req: &Request<'_>) -> Result<Ructe, Status> {
    let (conn, rockets) = error_context(req)
        .await
        .ok_or(Status::InternalServerError)?;
    Ok(render!(errors::not_found(&(&conn, &rockets).to_context())))
}

#[catch(422)]
pub async fn unprocessable_entity(req: &Request<'_>) -> Result<Ructe, Status> {
    let (conn, rockets) = error_context(req)
        .await
        .ok_or(Status::InternalServerError)?;
    Ok(render!(errors::unprocessable_entity(
        &(&conn, &rockets).to_context()
    )))
}

#[catch(500)]
pub async fn server_error(req: &Request<'_>) -> Result<Ructe, Status> {
    let (conn, rockets) = error_context(req)
        .await
        .ok_or(Status::InternalServerError)?;
    Ok(render!(errors::server_error(&(&conn, &rockets).to_context())))
}

#[post("/csrf-violation?<target>")]
pub fn csrf_violation(target: Option<String>, conn: DbConn, rockets: PresenceRocket) -> Ructe {
    if let Some(uri) = target {
        warn!("Csrf violation while accessing \"{}\"", uri)
    }
    render!(errors::csrf(&(&conn, &rockets).to_context()))
}
