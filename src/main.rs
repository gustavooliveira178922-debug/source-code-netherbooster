mod content;
mod github;

use axum::{
    extract::State,
    response::Html,
    routing::get,
    Json, Router,
};
use std::{env, net::SocketAddr, sync::Arc, time::{SystemTime, UNIX_EPOCH}};
use tokio::{net::TcpListener, sync::RwLock, time::{sleep, Duration}};
use tower_http::{services::ServeDir, trace::TraceLayer};
use tracing::{info, warn};

#[derive(Clone)]
struct AppState {
    repo: Option<String>,
    client: reqwest::Client,
    feed: Arc<RwLock<github::FeedSnapshot>>,
}

#[derive(serde::Serialize)]
struct StatusResponse {
    ok: bool,
    service: &'static str,
    github_repository_configured: bool,
    feed_source: String,
    checked_at_unix: u64,
}

fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

async fn home() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

async fn updates(State(state): State<AppState>) -> Json<github::FeedSnapshot> {
    Json(state.feed.read().await.clone())
}

async fn status(State(state): State<AppState>) -> Json<StatusResponse> {
    let feed = state.feed.read().await;
    Json(StatusResponse {
        ok: true,
        service: "NetherBoost website",
        github_repository_configured: state.repo.is_some(),
        feed_source: feed.source.clone(),
        checked_at_unix: feed.checked_at_unix,
    })
}

async fn tips() -> Json<Vec<content::Tip>> {
    Json(content::tips())
}

async fn versions() -> Json<Vec<content::VersionInfo>> {
    Json(content::versions())
}

async fn refresh_github_loop(state: AppState) {
    let Some(repo) = state.repo.clone() else {
        info!("GITHUB_REPOSITORY não definido; usando feed local até a configuração ser adicionada");
        return;
    };

    loop {
        match github::fetch_releases(&state.client, &repo).await {
            Ok(releases) => {
                let mut feed = state.feed.write().await;
                feed.source = "github".to_string();
                feed.connected = true;
                feed.repository_url = Some(format!("https://github.com/{repo}"));
                feed.checked_at_unix = unix_now();
                feed.error = None;
                feed.updates = releases;
                info!(repository = %repo, count = feed.updates.len(), "Feed de releases atualizado");
            }
            Err(error) => {
                warn!(repository = %repo, %error, "Não foi possível atualizar o feed do GitHub");
                let mut feed = state.feed.write().await;
                feed.source = "github".to_string();
                feed.repository_url = Some(format!("https://github.com/{repo}"));
                feed.checked_at_unix = unix_now();
                feed.error = Some("Não foi possível consultar as Releases do GitHub. O último feed disponível foi mantido.".to_string());
            }
        }
        sleep(Duration::from_secs(60)).await;
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(env::var("RUST_LOG").unwrap_or_else(|_| "netherboost_site=info,tower_http=info".into()))
        .init();

    let repo = env::var("GITHUB_REPOSITORY").ok().filter(|value| {
        let parts: Vec<&str> = value.split('/').collect();
        parts.len() == 2 && parts.iter().all(|part| {
            !part.is_empty() && part.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
            })
        })
    });
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(reqwest::header::ACCEPT, "application/vnd.github+json".parse()?);
    if let Ok(token) = env::var("GITHUB_TOKEN") {
        if !token.trim().is_empty() {
            headers.insert(reqwest::header::AUTHORIZATION, format!("Bearer {token}").parse()?);
        }
    }
    let client = reqwest::Client::builder()
        .default_headers(headers)
        .user_agent("NetherBoost-Site/0.1 (+https://github.com)")
        .timeout(Duration::from_secs(10))
        .build()?;

    let initial_feed = github::FeedSnapshot::local(unix_now());
    let state = AppState {
        repo,
        client,
        feed: Arc::new(RwLock::new(initial_feed)),
    };

    tokio::spawn(refresh_github_loop(state.clone()));

    let app = Router::new()
        .route("/", get(home))
        .route("/api/updates", get(updates))
        .route("/api/tips", get(tips))
        .route("/api/versions", get(versions))
        .route("/api/status", get(status))
        .fallback_service(ServeDir::new("static"))
        .layer(TraceLayer::new_for_http())
        .with_state(state.clone());

    let address: SocketAddr = env::var("BIND_ADDR")
        .unwrap_or_else(|_| "0.0.0.0:3000".to_string())
        .parse()?;
    let listener = TcpListener::bind(address).await?;
    info!(%address, "NetherBoost website iniciado");

    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
            info!("Encerrando servidor web");
        })
        .await?;
    Ok(())
}
