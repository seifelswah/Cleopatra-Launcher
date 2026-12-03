use serde::{Deserialize, Serialize};

const API_BASE: &str = "https://api.modrinth.com/v2";
const USER_AGENT: &str = "CleopatraLauncher/0.1.0 (Minecraft Java launcher)";

fn allowed_api_host(url: &reqwest::Url) -> bool {
    url.scheme() == "https" && matches!(url.host_str().unwrap_or_default(), "api.modrinth.com")
}

fn allowed_download_host(url: &reqwest::Url) -> bool {
    url.scheme() == "https"
        && matches!(
            url.host_str().unwrap_or_default(),
            "cdn.modrinth.com" | "cdn-raw.modrinth.com"
        )
}

pub fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if allowed_api_host(attempt.url()) || allowed_download_host(attempt.url()) {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .build()
        .map_err(|error| format!("Create Modrinth HTTPS client: {error}"))
}

pub fn allowed_download(url: &str) -> bool {
    reqwest::Url::parse(url).is_ok_and(|url| allowed_download_host(&url))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ContentType {
    Mod,
    ResourcePack,
    Shader,
}

impl ContentType {
    pub const ALL: [Self; 3] = [Self::Mod, Self::ResourcePack, Self::Shader];

    pub fn project_type(self) -> &'static str {
        match self {
            Self::Mod => "mod",
            Self::ResourcePack => "resourcepack",
            Self::Shader => "shader",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Mod => "Mods",
            Self::ResourcePack => "Resource packs",
            Self::Shader => "Shaders",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SearchIndex {
    #[default]
    Relevance,
    Downloads,
    Follows,
    Newest,
    Updated,
}

impl SearchIndex {
    pub fn api_name(self) -> &'static str {
        match self {
            Self::Relevance => "relevance",
            Self::Downloads => "downloads",
            Self::Follows => "follows",
            Self::Newest => "newest",
            Self::Updated => "updated",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Relevance => "Relevance",
            Self::Downloads => "Downloads",
            Self::Follows => "Followers",
            Self::Newest => "Newest",
            Self::Updated => "Recently updated",
        }
    }
}

#[derive(Clone, Debug)]
pub struct SearchRequest {
    pub query: String,
    pub content_type: ContentType,
    pub game_version: Option<String>,
    pub loader: Option<String>,
    pub category: Option<String>,
    pub index: SearchIndex,
    pub offset: usize,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SearchResults {
    pub hits: Vec<SearchHit>,
    pub total_hits: u64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SearchHit {
    pub project_id: String,
    pub title: String,
    pub description: String,
    pub author: String,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub icon_url: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Project {
    pub id: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub followers: u64,
    #[serde(default)]
    pub icon_url: Option<String>,
    #[serde(default)]
    pub gallery: Vec<GalleryImage>,
    #[serde(default)]
    pub source_url: Option<String>,
    #[serde(default)]
    pub issues_url: Option<String>,
    #[serde(default)]
    pub wiki_url: Option<String>,
    #[serde(default)]
    pub discord_url: Option<String>,
    #[serde(default)]
    pub license: Option<License>,
    #[serde(default)]
    pub project_type: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct GalleryImage {
    pub url: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct License {
    pub id: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Version {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub version_number: String,
    #[serde(default)]
    pub dependencies: Vec<Dependency>,
    #[serde(default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub loaders: Vec<String>,
    #[serde(default)]
    pub version_type: String,
    #[serde(default)]
    pub date_published: Option<String>,
    #[serde(default)]
    pub files: Vec<VersionFile>,
}

impl Version {
    pub fn primary_file(&self) -> Option<&VersionFile> {
        self.files
            .iter()
            .find(|file| file.primary)
            .or_else(|| self.files.first())
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Dependency {
    #[serde(default)]
    pub version_id: Option<String>,
    #[serde(default)]
    pub project_id: Option<String>,
    #[serde(default)]
    pub file_name: Option<String>,
    pub dependency_type: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct VersionFile {
    pub url: String,
    pub filename: String,
    pub primary: bool,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub hashes: FileHashes,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct FileHashes {
    #[serde(default)]
    pub sha1: Option<String>,
    #[serde(default)]
    pub sha512: Option<String>,
}

async fn get<T: serde::de::DeserializeOwned>(
    url: &str,
    query: &[(&str, String)],
) -> Result<T, String> {
    let http = client()?;
    let response = http
        .get(url)
        .query(query)
        .send()
        .await
        .map_err(|error| format!("Request {url}: {error}"))?;
    if !allowed_api_host(response.url()) {
        return Err("Modrinth request redirected to an unexpected host".into());
    }
    let status = response.status();
    if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
        return Err("Modrinth rate limit reached. Wait a minute and try again.".into());
    }
    let body = response
        .text()
        .await
        .map_err(|error| format!("Read {url}: {error}"))?;
    if !status.is_success() {
        let message = serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|value| {
                value["description"]
                    .as_str()
                    .or_else(|| value["error"].as_str())
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| body.chars().take(200).collect());
        return Err(format!("Modrinth returned {status}: {message}"));
    }
    serde_json::from_str(&body).map_err(|error| format!("Parse Modrinth response: {error}"))
}

pub async fn search(request: &SearchRequest) -> Result<SearchResults, String> {
    let mut facets: Vec<Vec<String>> = vec![vec![format!(
        "project_type:{}",
        request.content_type.project_type()
    )]];
    let mut or_group = Vec::new();
    if let Some(version) = request.game_version.as_deref() {
        facets.push(vec![format!("versions:{version}")]);
    }
    if let Some(loader) = request.loader.as_deref() {
        // Loaders are exposed as categories in search, and a version can list
        // several, so match any of the relevant loader names.
        for item in loader.split(',') {
            or_group.push(format!("categories:{item}"));
        }
    }
    if let Some(category) = request.category.as_deref() {
        if !category.is_empty() {
            facets.push(vec![format!("categories:{category}")]);
        }
    }
    if !or_group.is_empty() {
        facets.push(or_group);
    }
    let facets = serde_json::to_string(&facets).map_err(|error| error.to_string())?;
    let url = format!("{API_BASE}/search");
    get(
        &url,
        &[
            ("query", request.query.clone()),
            ("facets", facets),
            ("index", request.index.api_name().to_owned()),
            ("offset", request.offset.to_string()),
            ("limit", "20".to_owned()),
        ],
    )
    .await
}

pub async fn project(id: &str) -> Result<Project, String> {
    get(&format!("{API_BASE}/project/{id}"), &[]).await
}

pub async fn project_versions(
    id: &str,
    game_version: Option<&str>,
    loader: Option<&str>,
) -> Result<Vec<Version>, String> {
    let mut query = vec![("include_changelog", "false".to_owned())];
    if let Some(version) = game_version {
        query.push((
            "game_versions",
            serde_json::to_string(&[version]).map_err(|error| error.to_string())?,
        ));
    }
    if let Some(loader) = loader {
        let loaders: Vec<&str> = loader.split(',').collect();
        query.push((
            "loaders",
            serde_json::to_string(&loaders).map_err(|error| error.to_string())?,
        ));
    }
    let mut versions: Vec<Version> =
        get(&format!("{API_BASE}/project/{id}/version"), &query).await?;
    versions.sort_by(|a, b| {
        b.date_published
            .as_deref()
            .unwrap_or_default()
            .cmp(a.date_published.as_deref().unwrap_or_default())
    });
    Ok(versions)
}

pub async fn version(id: &str) -> Result<Version, String> {
    get(&format!("{API_BASE}/version/{id}"), &[]).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restricts_metadata_and_download_hosts() {
        assert!(allowed_download(
            "https://cdn.modrinth.com/data/AABB/versions/1/mod.jar"
        ));
        assert!(!allowed_download("https://example.com/mod.jar"));
        assert!(!allowed_download("http://cdn.modrinth.com/mod.jar"));
        assert!(allowed_api_host(
            &reqwest::Url::parse("https://api.modrinth.com/v2/search").expect("url")
        ));
    }

    #[test]
    fn prefers_the_primary_version_file() {
        let version: Version = serde_json::from_value(serde_json::json!({
            "id": "v1",
            "project_id": "p1",
            "name": "Version",
            "version_number": "1.0",
            "files": [
                {"url": "https://cdn.modrinth.com/a.jar", "filename": "a.jar", "primary": false, "size": 1, "hashes": {}},
                {"url": "https://cdn.modrinth.com/b.jar", "filename": "b.jar", "primary": true, "size": 2, "hashes": {}}
            ]
        }))
        .expect("version");
        assert_eq!(
            version.primary_file().map(|file| file.filename.as_str()),
            Some("b.jar")
        );
    }
}
