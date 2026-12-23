use presence_common::headers::HeaderMap;

pub struct Headers(pub HeaderMap);

impl Headers {
    pub fn from_request(method: &str, uri: &str, headers: &HeaderMap) -> Self {
        let mut headers = headers.clone();
        headers.insert(
            "(request-target)",
            format!("{} {}", method.to_ascii_lowercase(), uri),
        );
        Headers(headers)
    }
}
