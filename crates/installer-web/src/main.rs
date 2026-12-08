mod config;
mod routes;
mod security;
mod static_files;

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use axum::middleware;
use axum::routing::{get, post};
use axum::Router;
use clap::Parser;

use config::Config;
use installer_core::AppState;
use security::{AuthLimiter, HostPolicy};

#[derive(Clone)]
pub(crate) struct ServerState {
    pub installer: Arc<AppState>,
    pub access_token: Arc<str>,
    pub auth_limiter: Arc<AuthLimiter>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let config = Config::parse();
    if let Err(message) = config.validate() {
        eprintln!("配置错误：{message}");
        std::process::exit(2);
    }

    let configured_token = config.configured_token().map(str::to_owned);
    let token_generated = configured_token.is_none();
    let access_token: Arc<str> = configured_token
        .unwrap_or_else(security::generate_token)
        .into();

    let state = ServerState {
        installer: installer_core::app_state::shared(),
        access_token: access_token.clone(),
        auth_limiter: Arc::new(AuthLimiter::default()),
    };
    let host_policy = Arc::new(HostPolicy::new(config.allowed_hosts()));

    let api = Router::new()
        .route("/api/tools", get(routes::list_tools))
        .route(
            "/api/install-tasks",
            get(routes::list_install_tasks).post(routes::start_install_task),
        )
        .route("/api/mirrors", get(routes::list_mirrors))
        .route(
            "/api/mirrors/probe",
            get(routes::probe_mirrors).post(routes::probe_mirrors),
        )
        .route("/api/node", get(routes::detect_node))
        .route("/api/fixes", get(routes::list_fixes))
        .route("/api/fixes/apply", post(routes::apply_fixes))
        .route("/api/fixes/remove", post(routes::remove_fixes))
        .route("/api/path/status", get(routes::check_path_status))
        .route("/api/path/add", post(routes::add_to_path))
        .route("/api/path/remove", post(routes::remove_from_path))
        .route("/api/logs", get(routes::get_logs))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            security::require_auth,
        ))
        .with_state(state);

    let app = Router::new()
        .merge(api)
        .fallback(static_files::static_handler)
        .layer(middleware::from_fn_with_state(
            host_policy,
            security::guard_host_and_origin,
        ));

    let addr = format!("{}:{}", config.host, config.port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind address");

    tracing::info!("ai-cli-installer Web Server listening on http://{}", addr);
    if config.remote_bind_without_allowed_hosts() {
        tracing::warn!(
            "当前监听 {}，但未配置 --allowed-host；远程访问时浏览器使用的主机名/IP 需通过 --allowed-host（或 INSTALLER_ALLOWED_HOSTS）加入白名单，否则会被拒绝",
            config.host
        );
    }

    // The token rides in the fragment: browsers never send `#...` to the
    // server, so it stays out of reverse-proxy access logs and Referer.
    let base = format!("http://{}:{}/", browser_host(&config.host), config.port);
    if token_generated {
        println!("已生成本次运行的访问令牌，请用浏览器打开：\n  {base}#token={access_token}");
    } else {
        println!("请用浏览器打开：{base}#token=<已配置的访问令牌>");
    }

    // Peer addresses feed the per-client auth failure limit.
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("server error");
}

/// Host to put in the printed URL: unspecified binds are reachable via
/// loopback of the same family (Windows `::` sockets are IPv6-only, so
/// `127.0.0.1` would be refused); IPv6 literals need brackets.
fn browser_host(bind: &str) -> String {
    let bare = bind.trim().trim_matches(['[', ']']);
    match bare.parse::<IpAddr>() {
        Ok(IpAddr::V4(ip)) if ip.is_unspecified() => "127.0.0.1".into(),
        Ok(IpAddr::V6(ip)) if ip.is_unspecified() => "[::1]".into(),
        Ok(IpAddr::V6(_)) => format!("[{bare}]"),
        _ => bare.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::browser_host;

    #[test]
    fn printed_url_host_is_browsable() {
        assert_eq!(browser_host("0.0.0.0"), "127.0.0.1");
        assert_eq!(browser_host("::"), "[::1]");
        assert_eq!(browser_host("[::]"), "[::1]");
        assert_eq!(browser_host("::1"), "[::1]");
        assert_eq!(browser_host("localhost"), "localhost");
        assert_eq!(browser_host("127.0.0.2"), "127.0.0.2");
        assert_eq!(browser_host("192.168.1.5"), "192.168.1.5");
    }
}
