use presence_common::utils::random_hex;
use rocket::{
    data::Data,
    fairing::{Fairing, Info, Kind},
    http::{uri::Origin, Cookie, Method, RawStr, SameSite},
    request::Request,
    response::Response,
};
use std::io::Cursor;

const CSRF_COOKIE: &str = "csrf-token";
const CSRF_FIELD: &str = "csrf-token";

/// CSRF protection that matches the previous `rocket_csrf` fairing:
/// verify mutating requests, skip inbox and API paths, and inject tokens into HTML forms.
pub struct CsrfFairing;

impl CsrfFairing {
    pub fn new() -> Self {
        CsrfFairing
    }

    fn is_safe(method: Method) -> bool {
        matches!(
            method,
            Method::Get | Method::Head | Method::Options | Method::Connect
        )
    }

    fn is_exception(path: &str) -> bool {
        path == "/inbox"
            || path.starts_with("/api/")
            || path == "/api"
            || (path.starts_with("/@/") && path.ends_with("/inbox"))
    }

    fn cookie_token(request: &Request<'_>) -> Option<String> {
        request
            .cookies()
            .get_private(CSRF_COOKIE)
            .map(|c| c.value().to_string())
    }

    /// The token for this request. Created once per request and cached: cookies added
    /// during response fairings are too late to reach the client, so the page token
    /// must be the one that went into the cookie in `on_request`.
    fn ensure_token(request: &Request<'_>) -> String {
        struct RequestToken(String);
        request
            .local_cache(|| {
                RequestToken(Self::cookie_token(request).unwrap_or_else(|| {
                    let token = random_hex();
                    request.cookies().add_private(
                        Cookie::build((CSRF_COOKIE, token.clone()))
                            .same_site(SameSite::Lax)
                            .http_only(true)
                            .build(),
                    );
                    token
                }))
            })
            .0
            .clone()
    }

    fn extract_token(
        body: &[u8],
        content_type: Option<&rocket::http::ContentType>,
    ) -> Option<String> {
        let text = std::str::from_utf8(body).ok()?;
        if content_type
            .map(|ct| ct.media_type().top() == "multipart")
            .unwrap_or(false)
        {
            let marker = format!("name=\"{}\"", CSRF_FIELD);
            let idx = text.find(&marker)?;
            let rest = &text[idx + marker.len()..];
            let rest = rest
                .split("\r\n\r\n")
                .nth(1)
                .or_else(|| rest.split("\n\n").nth(1))?;
            Some(rest.split(['\r', '\n']).next()?.trim().to_string())
        } else {
            for pair in text.split('&') {
                let mut parts = pair.splitn(2, '=');
                let key = parts.next()?;
                if key == CSRF_FIELD {
                    let value = parts.next().unwrap_or("");
                    return Some(percent_decode(value).unwrap_or_else(|| value.replace('+', " ")));
                }
            }
            None
        }
    }

    fn inject_forms(html: &str, token: &str) -> String {
        let mut out = String::with_capacity(html.len() + 64);
        let mut rest = html;
        let needle = "<form";
        while let Some(idx) = rest.to_ascii_lowercase().find(needle) {
            out.push_str(&rest[..idx]);
            let after = &rest[idx..];
            if let Some(end) = after.find('>') {
                out.push_str(&after[..=end]);
                out.push_str(&format!(
                    r#"<input type="hidden" name="{}" value="{}"/>"#,
                    CSRF_FIELD, token
                ));
                rest = &after[end + 1..];
            } else {
                out.push_str(after);
                rest = "";
                break;
            }
        }
        out.push_str(rest);
        out
    }

    fn violate(request: &mut Request<'_>) {
        let target = request.uri().to_string();
        let encoded = RawStr::new(&target).percent_encode().into_owned();
        let dest = format!("/csrf-violation?target={}", encoded.as_str());
        if let Ok(origin) = Origin::parse_owned(dest) {
            request.set_uri(origin);
            request.set_method(Method::Post);
        }
    }
}

fn percent_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok()?;
                out.push(u8::from_str_radix(hex, 16).ok()?);
                i += 3;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}

#[rocket::async_trait]
impl Fairing for CsrfFairing {
    fn info(&self) -> Info {
        Info {
            name: "CSRF",
            kind: Kind::Request | Kind::Response,
        }
    }

    async fn on_request(&self, request: &mut Request<'_>, data: &mut Data<'_>) {
        let _ = Self::ensure_token(request);
        if Self::is_safe(request.method()) {
            return;
        }
        let path = request.uri().path().to_string();
        if Self::is_exception(&path) {
            return;
        }
        if request.cookies().iter().count() == 0 {
            return;
        }

        let peeked = data.peek(512).await;
        let submitted = Self::extract_token(peeked, request.content_type());
        let cookie = Self::cookie_token(request);
        if submitted.as_deref() == cookie.as_deref() && cookie.is_some() {
            return;
        }
        Self::violate(request);
    }

    async fn on_response<'r>(&self, request: &'r Request<'_>, response: &mut Response<'r>) {
        let token = Self::ensure_token(request);
        let is_html = response
            .content_type()
            .map(|ct| ct.media_type().sub() == "html")
            .unwrap_or(false);
        if !is_html {
            return;
        }
        if let Ok(bytes) = response.body_mut().to_bytes().await {
            if let Ok(html) = std::str::from_utf8(&bytes) {
                let injected = Self::inject_forms(html, &token);
                let len = injected.len();
                response.set_sized_body(len, Cursor::new(injected));
            }
        }
    }
}
