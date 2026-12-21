//! A tiny loopback HTTP server.
//!
//! It exists for two reasons:
//!  * browsers refuse to add Bilibili's Referer/UA headers to media requests;
//!  * cached cover art should be served locally.
//!
//! Audio streams are registered behind random tokens. The server never accepts
//! an arbitrary upstream URL from the webview.

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::header::{
    ACCEPT_ENCODING, ACCEPT_RANGES, ACCESS_CONTROL_ALLOW_ORIGIN, ACCESS_CONTROL_EXPOSE_HEADERS,
    CACHE_CONTROL, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, ETAG, IF_RANGE, LAST_MODIFIED,
    RANGE, REFERER, USER_AGENT,
};
use axum::http::{Method, Request, Response, StatusCode};
use axum::routing::get;
use axum::Router;
use reqwest::redirect::Policy;
use std::collections::HashMap;
use std::io;
use std::net::{Ipv4Addr, TcpListener};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

const BILIBILI_REFERER: &str = "https://www.bilibili.com";
const DESKTOP_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";
const STREAM_SESSION_TTL: Duration = Duration::from_secs(60 * 60);

// Ports Chromium/WebKit refuse to connect to. Avoid them when the OS hands us a
// random ephemeral port so the webview can always load local audio.
const BROWSER_BLOCKED_PORTS: &[u16] = &[
    0, 1, 7, 9, 11, 13, 15, 17, 19, 20, 21, 22, 23, 25, 37, 42, 43, 53, 69, 77, 79, 87, 95, 101,
    102, 103, 104, 109, 110, 111, 113, 115, 117, 119, 123, 135, 137, 139, 143, 161, 179, 389, 427,
    465, 512, 513, 514, 515, 526, 530, 531, 532, 540, 548, 554, 556, 563, 587, 601, 636, 989, 990,
    993, 995, 1719, 1720, 1723, 2049, 3659, 4045, 4190, 5060, 5061, 6000, 6566, 6665, 6666, 6667,
    6668, 6669, 6679, 6697, 10080,
];

#[derive(Clone)]
struct StreamEntry {
    url: String,
    expires_at: Instant,
}

#[derive(Clone)]
pub struct ProxyState {
    pub client: reqwest::Client,
    streams: Arc<RwLock<HashMap<String, StreamEntry>>>,
    covers_dir: Arc<PathBuf>,
}

impl ProxyState {
    pub fn new(covers_dir: PathBuf) -> Result<Self, String> {
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(6))
            .timeout(Duration::from_secs(90))
            .redirect(Policy::limited(8))
            .build()
            .map_err(|error| format!("无法创建音频代理客户端：{error}"))?;
        Ok(Self {
            client,
            streams: Arc::new(RwLock::new(HashMap::new())),
            covers_dir: Arc::new(covers_dir),
        })
    }

    pub async fn register_stream(&self, url: String) -> String {
        let token = uuid::Uuid::new_v4().simple().to_string();
        self.streams.write().await.insert(
            token.clone(),
            StreamEntry {
                url,
                expires_at: Instant::now() + STREAM_SESSION_TTL,
            },
        );
        token
    }
}

pub fn bind_browser_safe_loopback() -> io::Result<TcpListener> {
    let mut rejected = Vec::new();
    for _ in 0..32 {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let port = listener.local_addr()?.port();
        if !BROWSER_BLOCKED_PORTS.contains(&port) {
            listener.set_nonblocking(true)?;
            return Ok(listener);
        }
        rejected.push(listener);
    }
    Err(io::Error::new(
        io::ErrorKind::AddrNotAvailable,
        "没有可用的本地音频代理端口",
    ))
}

pub fn build_router(state: ProxyState) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/audio/{token}", get(proxy_audio).head(proxy_audio))
        .route("/covers/{file}", get(cover).head(cover))
        .with_state(state)
}

async fn proxy_audio(
    State(state): State<ProxyState>,
    Path(token): Path<String>,
    request: Request<Body>,
) -> Response<Body> {
    let method = request.method().clone();
    if method != Method::GET && method != Method::HEAD {
        return empty(StatusCode::METHOD_NOT_ALLOWED);
    }
    if token.len() != 32 || !token.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return empty(StatusCode::NOT_FOUND);
    }

    let entry = {
        let streams = state.streams.read().await;
        streams.get(&token).cloned()
    };
    let Some(entry) = entry else {
        return empty(StatusCode::NOT_FOUND);
    };
    if entry.expires_at <= Instant::now() {
        state.streams.write().await.remove(&token);
        return empty(StatusCode::GONE);
    }

    let mut upstream = match method {
        Method::HEAD => state.client.head(&entry.url),
        _ => state.client.get(&entry.url),
    }
    .header(REFERER, BILIBILI_REFERER)
    .header(USER_AGENT, DESKTOP_USER_AGENT)
    .header(ACCEPT_ENCODING, "identity");
    for name in [RANGE, IF_RANGE] {
        if let Some(value) = request.headers().get(&name) {
            upstream = upstream.header(&name, value.clone());
        }
    }

    let upstream = match upstream.send().await {
        Ok(response) => response,
        Err(error) => {
            eprintln!("[audio-proxy] upstream request failed: {error}");
            return empty(StatusCode::BAD_GATEWAY);
        }
    };
    let status = upstream.status();
    if !(status.is_success() || status.as_u16() == 206) {
        eprintln!("[audio-proxy] upstream returned HTTP {}", status.as_u16());
        return empty(StatusCode::from_u16(status.as_u16()).unwrap_or(StatusCode::BAD_GATEWAY));
    }

    let mut builder = Response::builder()
        .status(status)
        .header(ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(ACCEPT_RANGES, "bytes")
        .header(
            ACCESS_CONTROL_EXPOSE_HEADERS,
            "Accept-Ranges, Content-Length, Content-Range, Content-Type, ETag, Last-Modified",
        );
    for name in [
        CONTENT_LENGTH,
        CONTENT_RANGE,
        ETAG,
        LAST_MODIFIED,
        CACHE_CONTROL,
    ] {
        if let Some(value) = upstream.headers().get(&name) {
            builder = builder.header(name, value.clone());
        }
    }

    let upstream_type = upstream
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .unwrap_or("");
    let content_type = if upstream_type.is_empty()
        || upstream_type.eq_ignore_ascii_case("application/octet-stream")
    {
        "audio/mp4"
    } else {
        upstream_type
    };
    builder = builder.header(CONTENT_TYPE, content_type);

    let body = if method == Method::HEAD {
        Body::empty()
    } else {
        Body::from_stream(upstream.bytes_stream())
    };
    builder
        .body(body)
        .unwrap_or_else(|_| empty(StatusCode::INTERNAL_SERVER_ERROR))
}

async fn cover(
    State(state): State<ProxyState>,
    Path(file): Path<String>,
    request: Request<Body>,
) -> Response<Body> {
    let method = request.method();
    if method != Method::GET && method != Method::HEAD {
        return empty(StatusCode::METHOD_NOT_ALLOWED);
    }
    if file.is_empty()
        || file.len() > 120
        || !file
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'_' || byte == b'-')
    {
        return empty(StatusCode::BAD_REQUEST);
    }
    let path = state.covers_dir.join(&file);
    let bytes = match tokio::fs::read(&path).await {
        Ok(bytes) => bytes,
        Err(_) => return empty(StatusCode::NOT_FOUND),
    };
    let content_type = if file.ends_with(".png") {
        "image/png"
    } else if file.ends_with(".webp") {
        "image/webp"
    } else if file.ends_with(".gif") {
        "image/gif"
    } else {
        "image/jpeg"
    };
    let mut builder = Response::builder()
        .status(StatusCode::OK)
        .header(CONTENT_TYPE, content_type)
        .header(CACHE_CONTROL, "public, max-age=86400")
        .header(ACCESS_CONTROL_ALLOW_ORIGIN, "*");
    if method == Method::HEAD {
        builder = builder.header(CONTENT_LENGTH, bytes.len());
        return builder.body(Body::empty()).unwrap_or_else(|_| empty(StatusCode::INTERNAL_SERVER_ERROR));
    }
    builder
        .body(Body::from(bytes))
        .unwrap_or_else(|_| empty(StatusCode::INTERNAL_SERVER_ERROR))
}

fn empty(status: StatusCode) -> Response<Body> {
    let mut response = Response::new(Body::empty());
    *response.status_mut() = status;
    response
}
