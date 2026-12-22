use rocket::request::{FromRequest, Outcome, Request};
use rocket::http::{Header, HeaderMap};

pub struct Headers<'r>(pub HeaderMap<'r>);

#[rocket::async_trait]
impl<'r> FromRequest<'r> for Headers<'r> {
    type Error = ();

    async fn from_request(request: &'r Request<'_>) -> Outcome<Self, ()> {
        let mut headers = request.headers().clone();
        let ori = request.uri();
        let uri = if let Some(query) = ori.query() {
            format!("{}?{}", ori.path(), query)
        } else {
            ori.path().to_string()
        };
        headers.add(Header::new(
            "(request-target)",
            format!("{} {}", request.method().as_str().to_lowercase(), uri),
        ));
        Outcome::Success(Headers(headers))
    }
}
