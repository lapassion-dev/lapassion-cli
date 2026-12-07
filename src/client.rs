use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Default, Serialize, Deserialize)]
pub struct Config {
    pub current_server: Option<String>,
    #[serde(default)]
    pub sessions: BTreeMap<String, Session>,
    #[serde(default)]
    pub api_keys: BTreeMap<String, String>,
    #[serde(default)]
    pub api_key_users: BTreeMap<String, User>,
    #[serde(default)]
    pub projects: BTreeMap<String, String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub username: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Session {
    pub user: User,
    pub token: String,
}

#[derive(Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
}

pub fn path() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("LAPASSION_CONFIG") {
        return Ok(path.into());
    }
    let directory = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
        .context("Set XDG_CONFIG_HOME, HOME, APPDATA, or LAPASSION_CONFIG")?;
    Ok(directory.join("lapassion/client.json"))
}

impl Config {
    pub fn load() -> Result<Self> {
        let path = path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let metadata = std::fs::symlink_metadata(&path)?;
        ensure!(
            metadata.is_file() && !metadata.file_type().is_symlink(),
            "CLI configuration must be a private regular file"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            ensure!(
                metadata.permissions().mode() & 0o077 == 0,
                "CLI configuration permissions must be 600"
            );
        }
        serde_json::from_slice(&std::fs::read(path)?).context("Reading CLI configuration")
    }

    pub fn save(&self) -> Result<()> {
        let path = path()?;
        let parent = path.parent().context("Invalid config path")?;
        std::fs::create_dir_all(parent)?;
        let temporary = parent.join(format!(".client-{}.tmp", std::process::id()));
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&temporary)?;
        use std::io::Write;
        file.write_all(&serde_json::to_vec_pretty(self)?)?;
        file.sync_all()?;
        std::fs::rename(temporary, path)?;
        Ok(())
    }

    pub fn active_user_id(&self, server: &str) -> Option<&str> {
        self.api_key_users
            .get(server)
            .map(|u| u.id.as_str())
            .or_else(|| self.sessions.get(server).map(|s| s.user.id.as_str()))
    }

    pub fn project_key(&self, server: &str, root: &Path) -> Result<String> {
        let user_id = self
            .active_user_id(server)
            .context("Authenticate first with 'lapassion auth' or 'lapassion login'")?;
        Ok(format!("{}\n{}\n{}", server, user_id, root.display()))
    }

    pub fn project(
        &self,
        server: &str,
        root: &Path,
        explicit: Option<uuid::Uuid>,
    ) -> Result<String> {
        if let Some(id) = explicit {
            return Ok(id.to_string());
        }
        self.projects
            .get(&self.project_key(server, root)?)
            .cloned()
            .context("Run 'lapassion project create' from this folder first")
    }
}

pub fn server(explicit: Option<String>, config: &Config) -> Result<String> {
    let value = explicit
        .or_else(|| std::env::var("LAPASSION_POOL_URL").ok())
        .or_else(|| std::env::var("POOL_URL").ok())
        .or_else(|| std::env::var("LAPASSION_VOICE_URL").ok())
        .filter(|value| !value.trim().is_empty())
        .or_else(|| config.current_server.clone())
        .unwrap_or_else(|| env!("LAPASSION_POOL_URL_EMBEDDED").to_owned());
    let url = reqwest::Url::parse(value.trim())?;
    ensure!(
        matches!(url.scheme(), "http" | "https")
            && url.host_str().is_some()
            && url.username().is_empty()
            && url.password().is_none()
            && url.query().is_none()
            && url.fragment().is_none(),
        "Provide a valid HTTP(S) pool URL without credentials or query parameters"
    );
    Ok(value.trim().trim_end_matches('/').to_owned())
}

pub fn resolve_token(explicit_key: Option<&str>, server: &str, config: &Config) -> Result<String> {
    explicit_key
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            std::env::var("LAPASSION_API_KEY")
                .ok()
                .filter(|v| !v.trim().is_empty())
        })
        .or_else(|| {
            std::env::var("LAPASSION_VOICE_API_KEY")
                .ok()
                .filter(|v| !v.trim().is_empty())
        })
        .or_else(|| config.api_keys.get(server).cloned())
        .or_else(|| config.sessions.get(server).map(|s| s.token.clone()))
        .with_context(|| {
            format!(
                "Not authenticated for {server}. Run 'lapassion auth' (API key) or 'lapassion login' first."
            )
        })
}

pub fn web_url(server: &str) -> String {
    std::env::var("LAPASSION_FRONTEND_URL")
        .ok()
        .map(|v| v.trim().trim_end_matches('/').to_owned())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| server.to_owned())
}

pub fn http() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(std::time::Duration::from_secs(15))
        .timeout(std::time::Duration::from_secs(3600))
        .user_agent(concat!("lapassion-cli/", env!("CARGO_PKG_VERSION")))
        .build()?)
}

pub fn request(
    http: &reqwest::Client,
    config: &Config,
    server: &str,
    explicit_key: Option<&str>,
    method: reqwest::Method,
    path: &str,
) -> Result<reqwest::RequestBuilder> {
    let token = resolve_token(explicit_key, server, config)?;
    Ok(http
        .request(method, format!("{server}{path}"))
        .bearer_auth(token))
}

pub async fn response(reply: reqwest::Response) -> Result<reqwest::Response> {
    if reply.status().is_success() {
        return Ok(reply);
    }
    let status = reply.status();
    let text = reply.text().await.unwrap_or_default();
    if status == reqwest::StatusCode::UNAUTHORIZED {
        bail!(
            "Unauthorized ({status}). Check your API key in Settings or re-run 'lapassion auth' / 'lapassion login'."
        );
    }
    bail!(
        "Pool returned {status}: {}",
        text.chars().take(4096).collect::<String>()
    )
}

pub fn read_json_input(path: &Path) -> Result<Value> {
    let raw = if path.as_os_str() == "-" {
        let mut buf = String::new();
        std::io::stdin()
            .read_to_string(&mut buf)
            .context("Reading JSON from stdin")?;
        buf
    } else {
        std::fs::read_to_string(path)
            .with_context(|| format!("Reading JSON file {}", path.display()))?
    };
    serde_json::from_str(&raw).context("Parsing input JSON")
}

/// Resolve (workspace, chapter_id, optional character_id) from a game workspace by slug or UUID.
pub async fn resolve_chapter_and_npc(
    http: &reqwest::Client,
    config: &Config,
    server: &str,
    explicit_key: Option<&str>,
    game: &str,
    chapter_ref: &str,
    npc_ref: Option<&str>,
) -> Result<(Value, String, Option<String>)> {
    let ws_res = response(
        request(
            http,
            config,
            server,
            explicit_key,
            reqwest::Method::GET,
            &format!("/api/games/{game}"),
        )?
        .send()
        .await?,
    )
    .await?;
    let ws: Value = ws_res.json().await?;

    let chapters = ws["chapters"]
        .as_array()
        .context("Invalid workspace response")?;
    let chapter = chapters
        .iter()
        .find(|c| {
            c["id"].as_str() == Some(chapter_ref)
                || c["slug"]
                    .as_str()
                    .is_some_and(|s| s.eq_ignore_ascii_case(chapter_ref))
        })
        .with_context(|| format!("Chapter '{chapter_ref}' not found in game '{game}'"))?;
    let chapter_id = chapter["id"]
        .as_str()
        .context("Missing chapter id")?
        .to_owned();

    let npc_id = if let Some(target_npc) = npc_ref {
        let chars = ws["characters"]
            .as_array()
            .context("Invalid characters array")?;
        let found = chars
            .iter()
            .find(|c| {
                c["chapter_id"].as_str() == Some(chapter_id.as_str())
                    && (c["id"].as_str() == Some(target_npc)
                        || c["character_key"]
                            .as_str()
                            .is_some_and(|k| k.eq_ignore_ascii_case(target_npc)))
            })
            .with_context(|| format!("NPC '{target_npc}' not found in chapter '{chapter_ref}'"))?;
        Some(found["id"].as_str().context("Missing NPC id")?.to_owned())
    } else {
        None
    };

    Ok((ws, chapter_id, npc_id))
}
