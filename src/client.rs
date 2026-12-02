use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Default, Serialize, Deserialize)]
pub struct Config {
    pub current_server: Option<String>,
    #[serde(default)]
    pub sessions: BTreeMap<String, Session>,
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

    pub fn project_key(&self, server: &str, root: &Path) -> Result<String> {
        let user = &self
            .sessions
            .get(server)
            .context("Run lapassion login first")?
            .user;
        Ok(format!("{}\n{}\n{}", server, user.id, root.display()))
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
            .context("Run lapassion project create from this folder first")
    }
}

pub fn server(explicit: Option<String>, config: &Config) -> Result<String> {
    let value = explicit
        .or_else(|| std::env::var("LAPASSION_POOL_URL").ok())
        .or_else(|| std::env::var("POOL_URL").ok())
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
    method: reqwest::Method,
    path: &str,
) -> Result<reqwest::RequestBuilder> {
    Ok(http.request(method, format!("{server}{path}")).bearer_auth(
        &config
            .sessions
            .get(server)
            .context("Run lapassion login first")?
            .token,
    ))
}

pub async fn response(reply: reqwest::Response) -> Result<reqwest::Response> {
    if reply.status().is_success() {
        return Ok(reply);
    }
    let status = reply.status();
    let text = reply.text().await?;
    if status == reqwest::StatusCode::UNAUTHORIZED {
        bail!("Session expired or invalid; run lapassion login");
    }
    bail!(
        "Pool returned {status}: {}",
        text.chars().take(4096).collect::<String>()
    )
}
