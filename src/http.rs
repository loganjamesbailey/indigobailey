//! HTTP surface: one page, one form, and the allow-listed files.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::rejection::FormRejection;
use axum::extract::{Form, Query, State};
use axum::http::{header, HeaderMap, HeaderName, HeaderValue, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::Router;
use serde::Deserialize;

use crate::assets::find_asset;
use crate::contact::{validate_contact, ContactInput};
use crate::render::{render_notice_page, render_page, Banner, PageView};
use crate::timeutil::year_from_unix_seconds;

pub const BODY_LIMIT: usize = 16 * 1024;

const CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'; object-src 'none'";

#[derive(Clone)]
pub struct AppState {
    rate: Arc<RateLimit>,
}

struct RateLimit {
    limit: u32,
    window: Duration,
    inner: Mutex<Window>,
}

struct Window {
    start: Instant,
    count: u32,
}

impl AppState {
    pub fn new() -> Self {
        Self::from_parts(30, Duration::from_secs(60))
    }

    pub fn from_parts(limit: u32, window: Duration) -> Self {
        Self {
            rate: Arc::new(RateLimit {
                limit,
                window,
                inner: Mutex::new(Window {
                    start: Instant::now(),
                    count: 0,
                }),
            }),
        }
    }

    fn allow_post(&self) -> bool {
        if self.rate.limit == 0 {
            return false;
        }
        let mut window = match self.rate.inner.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let now = Instant::now();
        if now.duration_since(window.start) >= self.rate.window {
            window.start = now;
            window.count = 1;
            return true;
        }
        if window.count >= self.rate.limit {
            return false;
        }
        window.count += 1;
        true
    }
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(home))
        .route("/contact", post(submit_contact))
        .fallback(get(serve_asset))
        .layer(axum::extract::DefaultBodyLimit::max(BODY_LIMIT))
        .with_state(state)
}

async fn home(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<HomeQuery>,
) -> Response {
    let Some(session) = issue(&headers) else {
        return unavailable();
    };
    let banner = if query.received.as_deref() == Some("1") {
        Banner::Accepted
    } else {
        Banner::None
    };
    document(StatusCode::OK, &state, &session, "", "", "", &[], banner)
}

async fn submit_contact(
    State(state): State<AppState>,
    headers: HeaderMap,
    form: Result<Form<ContactForm>, FormRejection>,
) -> Response {
    if !state.allow_post() {
        let Some(token) = csrf_cookie(&headers) else {
            return html(
                StatusCode::TOO_MANY_REQUESTS,
                render_notice_page(crate::contact::CONTACT_LIMITED),
                None,
            );
        };
        return document(
            StatusCode::TOO_MANY_REQUESTS,
            &state,
            &Session {
                token,
                fresh: false,
            },
            "",
            "",
            "",
            &[],
            Banner::Limited,
        );
    }
    let form = match form {
        Ok(Form(form)) => form,
        Err(rejection) => {
            let status = rejection.into_response().status();
            return if status == StatusCode::PAYLOAD_TOO_LARGE {
                html(
                    StatusCode::PAYLOAD_TOO_LARGE,
                    render_notice_page("The note is too large."),
                    None,
                )
            } else {
                html(
                    StatusCode::BAD_REQUEST,
                    render_notice_page("The form could not be read."),
                    None,
                )
            };
        }
    };

    let provided = form.csrf.unwrap_or_default();
    let cookie = csrf_cookie(&headers).unwrap_or_default();
    if !tokens_match(&cookie, &provided) {
        let Some(session) = fresh_session() else {
            return unavailable();
        };
        return document(
            StatusCode::FORBIDDEN,
            &state,
            &session,
            "",
            "",
            "",
            &[],
            Banner::Expired,
        );
    }

    let session = Session {
        token: cookie,
        fresh: false,
    };
    let input = ContactInput {
        name: form.name.unwrap_or_default(),
        email: form.email.unwrap_or_default(),
        message: form.message.unwrap_or_default(),
    };
    match validate_contact(&input) {
        Ok(()) => see_other("/?received=1"),
        Err(issues) => document(
            StatusCode::UNPROCESSABLE_ENTITY,
            &state,
            &session,
            &input.name,
            &input.email,
            &input.message,
            &issues,
            Banner::Invalid,
        ),
    }
}

async fn serve_asset(uri: Uri) -> Response {
    match find_asset(uri.path()) {
        Some(asset) => {
            let mut response = Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, asset.content_type)
                .body(axum::body::Body::from(asset.body))
                .unwrap_or_else(|_| {
                    (StatusCode::INTERNAL_SERVER_ERROR, "unavailable").into_response()
                });
            apply_asset_headers(response.headers_mut());
            response
        }
        None => html(StatusCode::NOT_FOUND, render_notice_page("Not found"), None),
    }
}

#[derive(Deserialize)]
struct HomeQuery {
    received: Option<String>,
}

#[derive(Deserialize)]
struct ContactForm {
    csrf: Option<String>,
    name: Option<String>,
    email: Option<String>,
    message: Option<String>,
}

struct Session {
    token: String,
    fresh: bool,
}

fn issue(headers: &HeaderMap) -> Option<Session> {
    if let Some(token) = csrf_cookie(headers) {
        return Some(Session {
            token,
            fresh: false,
        });
    }
    fresh_session()
}

fn fresh_session() -> Option<Session> {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).ok()?;
    Some(Session {
        token: hex_encode(&bytes),
        fresh: true,
    })
}

fn csrf_cookie(headers: &HeaderMap) -> Option<String> {
    let raw = headers.get(header::COOKIE)?.to_str().ok()?;
    let mut found = None;
    for part in raw.split(';') {
        let Some((name, value)) = part.trim().split_once('=') else {
            continue;
        };
        if name.trim() == "__Host-csrf" && is_hex_token(value.trim()) {
            found = Some(value.trim().to_string());
        }
    }
    found
}

fn is_hex_token(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

fn document(
    status: StatusCode,
    _state: &AppState,
    session: &Session,
    name: &str,
    email: &str,
    message: &str,
    issues: &[crate::contact::ContactIssue],
    banner: Banner,
) -> Response {
    let body = render_page(&PageView {
        year: current_year(),
        csrf_token: &session.token,
        name,
        email,
        message,
        issues,
        banner,
    });
    let cookie = if session.fresh {
        Some(session.token.as_str())
    } else {
        None
    };
    html(status, body, cookie)
}

fn see_other(location: &'static str) -> Response {
    let mut response = Redirect::to(location).into_response();
    apply_document_headers(response.headers_mut());
    response
}

fn unavailable() -> Response {
    html(
        StatusCode::INTERNAL_SERVER_ERROR,
        render_notice_page("The page could not be prepared."),
        None,
    )
}

fn html(status: StatusCode, body: String, cookie: Option<&str>) -> Response {
    let mut response = (status, Html(body)).into_response();
    apply_document_headers(response.headers_mut());
    if let Some(token) = cookie {
        if let Ok(value) = HeaderValue::from_str(&format!(
            "__Host-csrf={token}; HttpOnly; Secure; SameSite=Strict; Path=/; Max-Age=86400"
        )) {
            response.headers_mut().insert(header::SET_COOKIE, value);
        }
    }
    response
}

fn apply_document_headers(headers: &mut HeaderMap) {
    insert_common(headers);
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(CSP),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
}

fn apply_asset_headers(headers: &mut HeaderMap) {
    insert_common(headers);
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=86400"),
    );
}

fn insert_common(headers: &mut HeaderMap) {
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
}

fn current_year() -> i32 {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|duration| i64::try_from(duration.as_secs()).ok())
        .unwrap_or(0);
    year_from_unix_seconds(seconds).unwrap_or(1970)
}

fn tokens_match(expected: &str, provided: &str) -> bool {
    let left = expected.as_bytes();
    let right = provided.as_bytes();
    if left.len() != right.len() || left.is_empty() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in left.iter().zip(right.iter()) {
        diff |= a ^ b;
    }
    diff == 0
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[test]
    fn csrf_compare_rejects_empty_and_prefixes() {
        assert!(!tokens_match("", ""));
        assert!(!tokens_match("abcd", "abc"));
        assert!(!tokens_match("abcd", "abce"));
        assert!(tokens_match("abcd", "abcd"));
    }

    fn router_with_limit(limit: u32) -> Router {
        router(AppState::from_parts(limit, Duration::from_secs(60)))
    }

    struct BrowserSession {
        token: String,
        cookie: String,
    }

    async fn open_session(app: &Router) -> BrowserSession {
        let (status, headers, body) = send(app, get("/")).await;
        assert_eq!(status, StatusCode::OK);
        let html = String::from_utf8(body).unwrap();
        let token = csrf_from_html(&html);
        let set = headers
            .get(header::SET_COOKIE)
            .expect("set-cookie")
            .to_str()
            .unwrap();
        assert!(set.starts_with(&format!("__Host-csrf={token};")));
        assert!(set.contains("HttpOnly"));
        assert!(set.contains("Secure"));
        assert!(set.contains("SameSite=Strict"));
        assert!(set.contains("Path=/"));
        assert!(!set.contains("Domain="));
        BrowserSession {
            token: token.clone(),
            cookie: format!("__Host-csrf={token}"),
        }
    }

    fn csrf_from_html(html: &str) -> String {
        let key = "name=\"csrf\" value=\"";
        let start = html.find(key).expect("csrf field") + key.len();
        let end = html[start..].find('"').expect("csrf end");
        html[start..start + end].to_string()
    }

    async fn send(app: &Router, request: Request<Body>) -> (StatusCode, HeaderMap, Vec<u8>) {
        let response = app.clone().oneshot(request).await.expect("response");
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = response
            .into_body()
            .collect()
            .await
            .expect("body")
            .to_bytes()
            .to_vec();
        (status, headers, bytes)
    }

    fn get(path: &str) -> Request<Body> {
        Request::builder().uri(path).body(Body::empty()).unwrap()
    }

    fn post(path: &str, content_type: &str, body: impl Into<Vec<u8>>) -> Request<Body> {
        Request::builder()
            .method("POST")
            .uri(path)
            .header(header::CONTENT_TYPE, content_type)
            .body(Body::from(body.into()))
            .unwrap()
    }

    fn post_contact(cookie: Option<&str>, body: String) -> Request<Body> {
        let mut builder = Request::builder()
            .method("POST")
            .uri("/contact")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
        if let Some(cookie) = cookie {
            builder = builder.header(header::COOKIE, cookie);
        }
        builder.body(Body::from(body)).unwrap()
    }

    fn form_body(pairs: &[(&str, &str)]) -> String {
        pairs
            .iter()
            .map(|(key, value)| format!("{}={}", encode(key), encode(value)))
            .collect::<Vec<_>>()
            .join("&")
    }

    fn encode(value: &str) -> String {
        let mut out = String::new();
        for byte in value.bytes() {
            match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'*' => {
                    out.push(byte as char)
                }
                b' ' => out.push('+'),
                _ => out.push_str(&format!("%{byte:02X}")),
            }
        }
        out
    }

    #[tokio::test]
    async fn home_and_assets_match_the_site() {
        let app = router_with_limit(10);
        let session = open_session(&app).await;
        let (status, headers, body) = send(
            &app,
            Request::builder()
                .uri("/")
                .header(header::COOKIE, &session.cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(headers.get(header::SET_COOKIE).is_none());
        let html = String::from_utf8(body).unwrap();
        assert!(html.contains("Indigo Bailey — Writer &amp; Creative"));
        assert!(html.contains(&format!("value=\"{}\"", session.token)));
        assert!(html.contains("The Quiet Between"));
        assert!(html.contains("Pressed Flowers"));
        assert!(html.contains("On Borrowed Light"));
        assert!(html.contains("Midnight Correspondences"));
        assert!(html.contains("mailto:hello@indigobailey.life"));
        assert_eq!(
            headers.get(header::X_CONTENT_TYPE_OPTIONS).unwrap(),
            "nosniff"
        );
        assert_eq!(headers.get(header::X_FRAME_OPTIONS).unwrap(), "DENY");
        assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
        let csp = headers
            .get(header::CONTENT_SECURITY_POLICY)
            .unwrap()
            .to_str()
            .unwrap();
        assert!(csp.contains("script-src 'self'"));
        assert!(!csp.contains("unsafe-inline"));
        assert!(headers.get(header::SET_COOKIE).is_none());

        let (status, headers, body) = send(&app, get("/indigo-bailey-portrait.PNG")).await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.starts_with(b"\x89PNG"));
        assert_eq!(headers.get(header::CONTENT_TYPE).unwrap(), "image/png");
        assert_eq!(
            headers.get(header::CACHE_CONTROL).unwrap(),
            "public, max-age=86400"
        );

        let (status, _, body) = send(&app, get("/fonts/Stolzl-Regular.woff2")).await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.starts_with(b"wOF2"));

        let (status, _, body) = send(&app, get("/site.js")).await;
        assert_eq!(status, StatusCode::OK);
        let js = String::from_utf8(body).unwrap();
        assert!(js.contains("scrollY > threshold"));
        assert!(!js.contains("innerHTML"));

        let (status, _, body) = send(&app, get("/styles/design-tokens.css")).await;
        assert_eq!(status, StatusCode::OK);
        assert!(String::from_utf8(body)
            .unwrap()
            .contains("--space-5xl: 199px;"));

        let (status, _, body) =
            send(&app, get("/?received=%3Cscript%3Ealert(1)%3C/script%3E")).await;
        assert_eq!(status, StatusCode::OK);
        let html = String::from_utf8(body).unwrap();
        assert!(!html.contains("<script>alert"));
        assert!(!html.contains(crate::contact::ACCEPTED_NOTICE));
    }

    #[tokio::test]
    async fn unknown_paths_do_not_reflect_or_escape_the_tree() {
        let app = router_with_limit(10);
        for path in [
            "/fonts/%2e%2e/Cargo.toml",
            "/CNAME",
            "/Cargo.toml",
            "/%3Cscript%3E",
            "/fonts/New%20Order%20Regular.woff2",
        ] {
            let (status, _, body) = send(&app, get(path)).await;
            if path.ends_with("woff2") {
                assert_eq!(status, StatusCode::OK, "{path}");
                assert!(body.starts_with(b"wOF2"));
                continue;
            }
            assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
            let text = String::from_utf8(body).unwrap();
            assert!(text.contains("Not found"));
            assert!(!text.contains("<script"));
            assert!(!text.contains("[package]"));
            assert!(!text.contains("indigobailey.life"));
        }
    }

    #[tokio::test]
    async fn contact_accepts_a_note_and_drops_it() {
        let app = router_with_limit(10);
        let session = open_session(&app).await;
        let secret = "a private note that must not be echoed";
        let (status, headers, body) = send(
            &app,
            post_contact(
                Some(&session.cookie),
                form_body(&[
                    ("csrf", &session.token),
                    ("name", "Indigo"),
                    ("email", "reader@example.com"),
                    ("message", secret),
                ]),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        assert_eq!(headers.get(header::LOCATION).unwrap(), "/?received=1");
        assert!(!String::from_utf8(body).unwrap().contains(secret));
        let (status, _, body) = send(&app, get("/?received=1")).await;
        assert_eq!(status, StatusCode::OK);
        let html = String::from_utf8(body).unwrap();
        assert!(html.contains(crate::contact::ACCEPTED_NOTICE));
        assert!(!html.contains(secret));
        assert!(!html.contains("reader@example.com"));
    }

    #[tokio::test]
    async fn contact_rejects_bad_input_without_executing_it() {
        let app = router_with_limit(10);
        let session = open_session(&app).await;
        let (status, _, body) = send(
            &app,
            post_contact(
                Some(&session.cookie),
                form_body(&[
                    ("csrf", &session.token),
                    ("name", "\"><script>alert(1)</script>"),
                    ("email", "not-an-email"),
                    ("message", "</textarea><script>alert(1)</script>"),
                ]),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        let html = String::from_utf8(body).unwrap();
        assert!(html.contains("Enter an email address like name@example.com."));
        assert!(html.contains("&lt;script&gt;"));
        assert!(!html.contains("<script>alert"));
        assert!(!html.contains("</textarea><script>"));
    }

    #[tokio::test]
    async fn tokens_are_per_browser_and_rate_limit_drops_the_note() {
        let app = router_with_limit(4);
        let first = open_session(&app).await;
        let second = open_session(&app).await;
        assert_ne!(first.token, second.token);
        let (status, _, body) = send(
            &app,
            post_contact(
                Some(&first.cookie),
                form_body(&[
                    ("csrf", &second.token),
                    ("name", "Indigo"),
                    ("email", "reader@example.com"),
                    ("message", "cross-session-secret"),
                ]),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert!(!String::from_utf8(body)
            .unwrap()
            .contains("cross-session-secret"));

        let app = router_with_limit(2);
        let secret = "rate-limit-secret-note";
        let (status, _, body) = send(
            &app,
            post_contact(
                None,
                form_body(&[
                    ("csrf", "wrong-token"),
                    ("name", "Indigo"),
                    ("email", "reader@example.com"),
                    ("message", secret),
                ]),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        let html = String::from_utf8(body).unwrap();
        assert!(html.contains(crate::contact::CONTACT_EXPIRED));
        assert!(!html.contains(secret));

        let (status, _, _) = send(
            &app,
            post_contact(None, form_body(&[("csrf", "wrong-token")])),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);

        let (status, _, body) = send(
            &app,
            post_contact(
                None,
                form_body(&[("csrf", "wrong-token"), ("message", secret)]),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
        let html = String::from_utf8(body).unwrap();
        assert!(html.contains(crate::contact::CONTACT_LIMITED));
        assert!(!html.contains(secret));
    }

    #[tokio::test]
    async fn oversized_and_foreign_bodies_are_refused() {
        let app = router_with_limit(10);
        let blob = vec![b'Z'; BODY_LIMIT + 64];
        let (status, _, body) = send(
            &app,
            post("/contact", "application/x-www-form-urlencoded", blob),
        )
        .await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
        let text = String::from_utf8(body).unwrap();
        assert!(text.contains("too large"));
        assert!(!text.contains("ZZZZ"));

        let (status, _, body) = send(
            &app,
            post(
                "/contact",
                "text/plain",
                b"message=secret-plain-body".to_vec(),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(!String::from_utf8(body)
            .unwrap()
            .contains("secret-plain-body"));
    }

    #[tokio::test]
    async fn wrong_methods_are_rejected() {
        let app = router_with_limit(10);
        let (status, _, _) = send(
            &app,
            post("/", "application/x-www-form-urlencoded", Vec::new()),
        )
        .await;
        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
        let (status, _, _) = send(&app, get("/contact")).await;
        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    }
}
