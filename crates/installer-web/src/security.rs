//! Request guards for the Web shell: access-token auth (with a per-client
//! failure limit), `Host` allow-list (DNS-rebinding defense) and `Origin`
//! checks for state-changing requests.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, Request, State};
use axum::http::{header, HeaderMap, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::ServerState;

/// 32 random bytes, hex-encoded.
pub(crate) fn generate_token() -> String {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("系统随机数源不可用");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Constant-time comparison so the token can't be guessed byte by byte.
pub(crate) fn token_matches(expected: &str, provided: Option<&str>) -> bool {
    let Some(provided) = provided else {
        return false;
    };
    let (a, b) = (expected.as_bytes(), provided.as_bytes());
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Failed token checks allowed per client address within [`FAILURE_WINDOW`]
/// before further attempts get `429` until the window ends. Slows online
/// guessing of a weak operator-chosen token to a crawl.
const MAX_FAILURES: u32 = 10;
const FAILURE_WINDOW: Duration = Duration::from_secs(60);
/// Bound on tracked addresses, so a flood of spoofed sources can't grow the
/// map without limit.
const MAX_TRACKED: usize = 4096;

#[derive(Default)]
pub(crate) struct AuthLimiter {
    failures: Mutex<HashMap<IpAddr, (u32, Instant)>>,
}

impl AuthLimiter {
    fn blocked(&self, ip: IpAddr, now: Instant) -> bool {
        let Ok(map) = self.failures.lock() else {
            return false;
        };
        map.get(&ip).is_some_and(|(count, since)| {
            *count >= MAX_FAILURES && now.duration_since(*since) < FAILURE_WINDOW
        })
    }

    fn record_failure(&self, ip: IpAddr, now: Instant) {
        let Ok(mut map) = self.failures.lock() else {
            return;
        };
        if map.len() >= MAX_TRACKED {
            map.retain(|_, (_, since)| now.duration_since(*since) < FAILURE_WINDOW);
        }
        let entry = map.entry(ip).or_insert((0, now));
        if now.duration_since(entry.1) >= FAILURE_WINDOW {
            *entry = (0, now);
        }
        entry.0 = entry.0.saturating_add(1);
    }
}

pub(crate) async fn require_auth(
    State(state): State<ServerState>,
    request: Request,
    next: Next,
) -> Response {
    // Behind a reverse proxy every request shares the proxy's address; the
    // limit then applies to all clients together, which is still the safe
    // direction.
    let ip = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|info| info.0.ip())
        .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
    let now = Instant::now();
    if state.auth_limiter.blocked(ip, now) {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            "令牌校验失败次数过多，请稍后再试",
        )
            .into_response();
    }
    let provided = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "));
    if token_matches(&state.access_token, provided) {
        next.run(request).await
    } else {
        state.auth_limiter.record_failure(ip, now);
        unauthorized()
    }
}

pub(crate) fn unauthorized() -> Response {
    (StatusCode::UNAUTHORIZED, "缺少或无效的访问令牌").into_response()
}

/// Lower-cased `Host` values the server answers to (see
/// `Config::allowed_hosts`).
#[derive(Debug)]
pub(crate) struct HostPolicy {
    allowed: Vec<String>,
}

impl HostPolicy {
    pub fn new(allowed: Vec<String>) -> Self {
        Self {
            allowed: allowed
                .into_iter()
                .map(|h| h.to_ascii_lowercase())
                .collect(),
        }
    }

    pub fn host_allowed(&self, host: &str) -> bool {
        let host = host.trim().to_ascii_lowercase();
        self.allowed.contains(&host)
    }

    /// `Origin` is `scheme://host[:port]` with no path; the authority must be
    /// one of the allowed hosts. `null` and non-http(s) origins are rejected.
    pub fn origin_allowed(&self, origin: &str) -> bool {
        let origin = origin.trim();
        let authority = origin
            .strip_prefix("http://")
            .or_else(|| origin.strip_prefix("https://"));
        match authority {
            Some(authority) if !authority.is_empty() && !authority.contains('/') => {
                self.host_allowed(authority)
            }
            _ => false,
        }
    }

    pub fn check(
        &self,
        method: &Method,
        headers: &HeaderMap,
        uri_host: Option<&str>,
    ) -> Result<(), &'static str> {
        let host = headers
            .get(header::HOST)
            .and_then(|v| v.to_str().ok())
            .or(uri_host);
        if !host.is_some_and(|h| self.host_allowed(h)) {
            return Err("Host 不被允许；如需通过其他地址访问，请使用 --allowed-host 添加");
        }

        let needs_origin_check =
            !matches!(*method, Method::GET | Method::HEAD) || headers.contains_key(header::UPGRADE);
        if needs_origin_check {
            if let Some(origin) = headers.get(header::ORIGIN) {
                let ok = origin.to_str().is_ok_and(|o| self.origin_allowed(o));
                if !ok {
                    return Err("跨源请求被拒绝");
                }
            }
        }
        Ok(())
    }
}

pub(crate) async fn guard_host_and_origin(
    State(policy): State<Arc<HostPolicy>>,
    request: Request,
    next: Next,
) -> Response {
    let uri_host = request.uri().authority().map(|a| a.as_str().to_owned());
    match policy.check(request.method(), request.headers(), uri_host.as_deref()) {
        Ok(()) => next.run(request).await,
        Err(message) => (StatusCode::FORBIDDEN, message).into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    fn policy() -> HostPolicy {
        HostPolicy::new(vec![
            "127.0.0.1:3210".into(),
            "localhost:3210".into(),
            "[::1]:3210".into(),
            "Example.com".into(),
        ])
    }

    fn headers(pairs: &[(header::HeaderName, &str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            map.insert(name.clone(), HeaderValue::from_str(value).unwrap());
        }
        map
    }

    #[test]
    fn token_requires_exact_match() {
        assert!(token_matches("secret", Some("secret")));
        assert!(!token_matches("secret", None));
        assert!(!token_matches("secret", Some("wrong!")));
        assert!(!token_matches("secret", Some("secret2")));
        assert!(!token_matches("secret", Some("")));
    }

    #[test]
    fn generated_tokens_are_random_hex() {
        let a = generate_token();
        let b = generate_token();
        assert_eq!(a.len(), 64);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }

    #[test]
    fn host_header_must_be_allow_listed() {
        let p = policy();
        assert!(p.host_allowed("127.0.0.1:3210"));
        assert!(p.host_allowed("LOCALHOST:3210"));
        assert!(p.host_allowed("[::1]:3210"));
        assert!(p.host_allowed("example.com"));
        assert!(!p.host_allowed("127.0.0.1:9999"));
        assert!(!p.host_allowed("evil.com:3210"));
        assert!(!p.host_allowed("localhost"));
    }

    #[test]
    fn origin_must_match_allowed_host() {
        let p = policy();
        assert!(p.origin_allowed("http://127.0.0.1:3210"));
        assert!(p.origin_allowed("http://localhost:3210"));
        assert!(p.origin_allowed("https://example.com"));
        assert!(!p.origin_allowed("http://evil.com:3210"));
        assert!(!p.origin_allowed("null"));
        assert!(!p.origin_allowed("file://"));
        assert!(!p.origin_allowed("http://127.0.0.1:3210/path"));
    }

    #[test]
    fn repeated_failures_from_one_address_are_throttled() {
        let limiter = AuthLimiter::default();
        let attacker: IpAddr = "10.0.0.9".parse().unwrap();
        let other: IpAddr = "10.0.0.10".parse().unwrap();
        let start = Instant::now();
        for _ in 0..MAX_FAILURES {
            assert!(!limiter.blocked(attacker, start));
            limiter.record_failure(attacker, start);
        }
        assert!(limiter.blocked(attacker, start));
        assert!(!limiter.blocked(other, start));
        // The block lifts once the window has passed.
        let later = start + FAILURE_WINDOW;
        assert!(!limiter.blocked(attacker, later));
        limiter.record_failure(attacker, later);
        assert!(!limiter.blocked(attacker, later));
    }

    #[test]
    fn check_combines_host_and_origin_rules() {
        let p = policy();
        let ok_host = (header::HOST, "127.0.0.1:3210");

        assert!(p
            .check(&Method::GET, &headers(std::slice::from_ref(&ok_host)), None)
            .is_ok());
        assert!(p
            .check(
                &Method::GET,
                &headers(&[(header::HOST, "rebind.evil.com:3210")]),
                None
            )
            .is_err());
        assert!(p.check(&Method::GET, &HeaderMap::new(), None).is_err());
        assert!(p
            .check(&Method::GET, &HeaderMap::new(), Some("localhost:3210"))
            .is_ok());

        // Cross-origin GET is allowed (read-only, still token-protected)...
        let cross = (header::ORIGIN, "http://evil.com");
        assert!(p
            .check(
                &Method::GET,
                &headers(&[ok_host.clone(), cross.clone()]),
                None
            )
            .is_ok());
        // ...but not POST or any protocol upgrade.
        assert!(p
            .check(
                &Method::POST,
                &headers(&[ok_host.clone(), cross.clone()]),
                None
            )
            .is_err());
        assert!(p
            .check(
                &Method::GET,
                &headers(&[ok_host.clone(), cross, (header::UPGRADE, "websocket")]),
                None
            )
            .is_err());

        let same = (header::ORIGIN, "http://127.0.0.1:3210");
        assert!(p
            .check(&Method::POST, &headers(&[ok_host.clone(), same]), None)
            .is_ok());
        // Non-browser clients send no Origin.
        assert!(p.check(&Method::POST, &headers(&[ok_host]), None).is_ok());
    }
}
