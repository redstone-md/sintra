//! Downloads a skill directory through the GitHub contents API.

use crate::application::installer::SkillFetcher;
use crate::domain::digest::{SkillFiles, safe_relative};
use crate::domain::error::SkillError;
use crate::domain::source::GitHubSource;
use async_trait::async_trait;
use serde::Deserialize;
use std::time::Duration;

/// Most files in one skill.
const MAX_FILES: usize = 200;
/// Most bytes in one skill.
const MAX_BYTES: usize = 5 * 1024 * 1024;
/// Deepest directory level fetched.
const MAX_DEPTH: usize = 6;

#[derive(Deserialize)]
struct Entry {
    #[serde(rename = "type")]
    kind: String,
    path: String,
    size: Option<usize>,
    download_url: Option<String>,
}

/// Fetches the files under a repository path, one request per directory and
/// per file. A token (`GITHUB_TOKEN`) raises the rate limit and reaches
/// private repositories.
pub struct GitHubFetcher {
    client: reqwest::Client,
    token: Option<String>,
    api: String,
}

impl GitHubFetcher {
    /// A fetcher for api.github.com.
    pub fn new(token: Option<String>) -> Result<Self, SkillError> {
        let client = reqwest::Client::builder()
            .user_agent(concat!("sintra/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| SkillError::Download(e.to_string()))?;
        Ok(Self {
            client,
            token,
            api: "https://api.github.com".into(),
        })
    }

    async fn list(&self, source: &GitHubSource, path: &str) -> Result<Vec<Entry>, SkillError> {
        let url = format!(
            "{}/repos/{}/{}/contents/{path}",
            self.api, source.owner, source.repo
        );
        let mut request = self
            .client
            .get(url)
            .header("Accept", "application/vnd.github+json");
        if let Some(reference) = &source.reference {
            request = request.query(&[("ref", reference)]);
        }
        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }
        let response = request.send().await.map_err(download)?;
        if !response.status().is_success() {
            return Err(SkillError::Download(format!(
                "GitHub answered {} for {source}",
                response.status()
            )));
        }
        let body: serde_json::Value = response.json().await.map_err(download)?;
        if body.is_object() {
            return Err(SkillError::InvalidSource(format!(
                "{source} is a file; point at the directory that holds SKILL.md"
            )));
        }
        serde_json::from_value(body).map_err(|e| SkillError::Download(e.to_string()))
    }

    async fn download(&self, url: &str) -> Result<Vec<u8>, SkillError> {
        let mut request = self.client.get(url);
        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }
        let response = request.send().await.map_err(download)?;
        if !response.status().is_success() {
            return Err(SkillError::Download(format!(
                "{} for a file",
                response.status()
            )));
        }
        Ok(response.bytes().await.map_err(download)?.to_vec())
    }
}

#[async_trait]
impl SkillFetcher for GitHubFetcher {
    async fn fetch(&self, source: &GitHubSource) -> Result<SkillFiles, SkillError> {
        let mut files = SkillFiles::new();
        let mut total = 0;
        let mut pending = vec![(source.path.clone(), 0)];
        while let Some((dir, depth)) = pending.pop() {
            for entry in self.list(source, &dir).await? {
                // Hidden entries such as .github are not part of a skill.
                if entry
                    .path
                    .rsplit('/')
                    .next()
                    .is_some_and(|n| n.starts_with('.'))
                {
                    continue;
                }
                let relative = relative_to(&source.path, &entry.path)?;
                match entry.kind.as_str() {
                    "dir" if depth < MAX_DEPTH => pending.push((entry.path, depth + 1)),
                    "file" => {
                        total += entry.size.unwrap_or_default();
                        if files.len() >= MAX_FILES || total > MAX_BYTES {
                            return Err(SkillError::TooLarge(format!(
                                "more than {MAX_FILES} files or {} MiB",
                                MAX_BYTES / 1024 / 1024
                            )));
                        }
                        let url = entry.download_url.ok_or_else(|| {
                            SkillError::Download(format!("{relative} has no download URL"))
                        })?;
                        files.insert(relative, self.download(&url).await?);
                    }
                    _ => {}
                }
            }
        }
        Ok(files)
    }
}

/// `entry` relative to the skill directory `base`, checked to stay inside.
fn relative_to(base: &str, entry: &str) -> Result<String, SkillError> {
    let relative = match base {
        "" => entry,
        base => entry
            .strip_prefix(base)
            .and_then(|rest| rest.strip_prefix('/'))
            .unwrap_or_default(),
    };
    if safe_relative(relative) {
        Ok(relative.to_owned())
    } else {
        Err(SkillError::Download(format!("unexpected path {entry}")))
    }
}

fn download(error: reqwest::Error) -> SkillError {
    SkillError::Download(error.without_url().to_string())
}
