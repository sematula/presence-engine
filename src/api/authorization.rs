use presence_models::{self, api_tokens::ApiToken};
use rocket::{
    http::Status,
    request::{FromRequest, Outcome, Request},
};
use std::marker::PhantomData;

// Actions
pub trait Action {
    fn to_str() -> &'static str;
}
pub struct Read;
impl Action for Read {
    fn to_str() -> &'static str {
        "read"
    }
}
pub struct Write;
impl Action for Write {
    fn to_str() -> &'static str {
        "write"
    }
}

// Scopes
pub trait Scope {
    fn to_str() -> &'static str;
}
impl Scope for presence_models::posts::Post {
    fn to_str() -> &'static str {
        "posts"
    }
}

pub struct Authorization<A, S>(pub ApiToken, PhantomData<(A, S)>);

#[rocket::async_trait]
impl<'r, A, S> FromRequest<'r> for Authorization<A, S>
where
    A: Action + Send + Sync,
    S: Scope + Send + Sync,
{
    type Error = ();

    async fn from_request(request: &'r Request<'_>) -> Outcome<Authorization<A, S>, ()> {
        match request.guard::<ApiToken>().await {
            Outcome::Success(token) => {
                if token.can(A::to_str(), S::to_str()) {
                    Outcome::Success(Authorization(token, PhantomData))
                } else {
                    Outcome::Error((Status::Unauthorized, ()))
                }
            }
            _ => Outcome::Error((Status::Unauthorized, ())),
        }
    }
}
