use axum::{
    body::{Body, Bytes},
    extract::Request,
    http::{HeaderMap, HeaderName, HeaderValue, StatusCode},
    response::Response,
};
use presence_models::CONFIG;
use std::{
    net::TcpStream,
    sync::{
        atomic::{AtomicBool, Ordering},
        OnceLock,
    },
    thread,
    time::{Duration, Instant},
};

static ROCKET_PORT: OnceLock<u16> = OnceLock::new();
static PROXY_ENABLED: AtomicBool = AtomicBool::new(true);
/// Media upload accepts 32 MiB; leave room for multipart overhead.
pub(crate) const PROXY_BODY_LIMIT: usize = 40 * 1024 * 1024;

/// Lets request tests prove a route is mounted on Loco rather than proxied.
pub fn set_rocket_proxy_enabled(enabled: bool) {
    PROXY_ENABLED.store(enabled, Ordering::SeqCst);
}

pub fn rocket_internal_port() -> u16 {
    *ROCKET_PORT.get_or_init(|| {
        let public_port = CONFIG
            .rocket
            .as_ref()
            .map(|config| config.port)
            .unwrap_or(7878);
        public_port.saturating_add(10_000)
    })
}

pub fn start_rocket_beside_loco() {
    let port = rocket_internal_port();
    if TcpStream::connect(("127.0.0.1", port)).is_ok() {
        return;
    }

    thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("Rocket runtime");
        runtime.block_on(async move {
            let mut config = CONFIG.rocket.clone().expect("Rocket config");
            config.address = "127.0.0.1".parse().expect("loopback address");
            config.port = port;
            if let Err(error) = crate::build_rocket(config).launch().await {
                eprintln!("Rocket failed to launch beside Loco: {error}");
            }
        });
    });

    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if TcpStream::connect(("127.0.0.1", port)).is_ok() {
            return;
        }
        thread::sleep(Duration::from_millis(50));
    }
    panic!("Rocket did not start on 127.0.0.1:{}", port);
}

pub async fn proxy_to_rocket(request: Request) -> Response {
    if !PROXY_ENABLED.load(Ordering::SeqCst) {
        return Response::builder()
            .status(StatusCode::BAD_GATEWAY)
            .body(Body::from("Rocket proxy disabled"))
            .unwrap();
    }
    let port = rocket_internal_port();
    let path_and_query = request
        .uri()
        .path_and_query()
        .map(|value| value.as_str())
        .unwrap_or("/");
    let url = format!("http://127.0.0.1:{port}{path_and_query}");
    let method = request.method().clone();
    let headers = request.headers().clone();
    let body = match axum::body::to_bytes(request.into_body(), PROXY_BODY_LIMIT).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return Response::builder()
                .status(StatusCode::BAD_REQUEST)
                .body(Body::from("could not read request body"))
                .unwrap();
        }
    };

    match forward(method, url, headers, body).await {
        Ok(response) => response,
        Err(error) => Response::builder()
            .status(StatusCode::BAD_GATEWAY)
            .body(Body::from(format!("Rocket proxy error: {error}")))
            .unwrap(),
    }
}

async fn forward(
    method: axum::http::Method,
    url: String,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, reqwest::Error> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("Rocket proxy client");
    let mut builder = client.request(method, url);
    for (name, value) in headers.iter() {
        if is_hop_by_hop(name) {
            continue;
        }
        builder = builder.header(name, value);
    }
    let upstream = builder.body(body).send().await?;
    let status = upstream.status();
    let mut response = Response::builder().status(status);
    for (name, value) in upstream.headers().iter() {
        if name == HeaderName::from_static("transfer-encoding") {
            continue;
        }
        if let (Ok(name), Ok(value)) = (
            HeaderName::from_bytes(name.as_str().as_bytes()),
            HeaderValue::from_bytes(value.as_bytes()),
        ) {
            response = response.header(name, value);
        }
    }
    let bytes = upstream.bytes().await?;
    Ok(response.body(Body::from(bytes)).unwrap())
}

fn is_hop_by_hop(name: &HeaderName) -> bool {
    matches!(
        name.as_str(),
        "connection"
            | "keep-alive"
            | "proxy-authenticate"
            | "proxy-authorization"
            | "te"
            | "trailers"
            | "transfer-encoding"
            | "upgrade"
            | "content-length"
    )
}
