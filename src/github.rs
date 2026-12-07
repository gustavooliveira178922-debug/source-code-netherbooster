use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct ReleaseEntry {
    pub tag: String,
    pub title: String,
    pub body: String,
    pub url: String,
    pub published_at: Option<String>,
    pub prerelease: bool,
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub download_url: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct FeedSnapshot {
    pub source: String,
    pub connected: bool,
    pub repository_url: Option<String>,
    pub checked_at_unix: u64,
    pub error: Option<String>,
    pub updates: Vec<ReleaseEntry>,
}

impl FeedSnapshot {
    pub fn local(now: u64) -> Self {
        Self {
            source: "local".to_string(),
            connected: false,
            repository_url: None,
            checked_at_unix: now,
            error: None,
            updates: Vec::new(),
        }
    }
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    html_url: String,
    published_at: Option<String>,
    prerelease: bool,
    draft: bool,
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

pub async fn fetch_releases(
    client: &reqwest::Client,
    repository: &str,
) -> Result<Vec<ReleaseEntry>, Box<dyn std::error::Error + Send + Sync>> {
    let url = format!("https://api.github.com/repos/{repository}/releases?per_page=10");
    let releases: Vec<GithubRelease> = client.get(url).send().await?.error_for_status()?.json().await?;

    Ok(releases
        .into_iter()
        .filter(|release| !release.draft)
        .map(|release| ReleaseEntry {
            tag: release.tag_name,
            title: release.name.filter(|name| !name.trim().is_empty()).unwrap_or_else(|| "Nova versão".to_string()),
            body: release.body.unwrap_or_default().chars().take(4000).collect(),
            url: release.html_url,
            published_at: release.published_at,
            prerelease: release.prerelease,
            assets: release.assets.into_iter().map(|asset| ReleaseAsset {
                name: asset.name,
                download_url: asset.browser_download_url,
                size_bytes: asset.size,
            }).collect(),
        })
        .collect())
}
