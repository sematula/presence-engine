use presence_common::utils::percent_encode;
use rocket::response::{Flash, Redirect};

/**
* Redirects to the login page with a given message.
*
* Note that the message should be translated before passed to this function.
*/
pub fn requires_login<T: ToString>(message: &str, url: T) -> Flash<Redirect> {
    Flash::new(
        Redirect::to(format!("/login?m={}", percent_encode(message))),
        "callback",
        url.to_string(),
    )
}
