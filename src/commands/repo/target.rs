use super::store::{IndexEntry, RemoteEntry, RepoConfig, encode_segment, find_repo_root, load_config};
use crate::client;
use crate::commands::Context;
use anyhow::{Context as _, Result, bail, ensure};
use reqwest::Method;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct ParsedTarget {
    pub server: Option<String>,
    pub owner: Option<String>,
    pub slug: String,
}

#[derive(Debug, Clone)]
pub struct RepoRef {
    pub server: String,
    pub owner: String,
    pub slug: String,
}

impl RepoRef {
    pub fn api_base(&self) -> String {
        format!(
            "/api/repos/{}/{}",
            encode_segment(&self.owner),
            encode_segment(&self.slug)
        )
    }

    pub fn url(&self) -> String {
        format!("{}/{}/{}", self.server, self.owner, self.slug)
    }
}

#[derive(Debug, Clone)]
pub struct ResolvedRepo {
    pub server: String,
    pub owner: String,
    pub slug: String,
    pub repo_id: String,
    pub visibility: String,
    pub url: String,
    pub your_role: Option<String>,
    pub remote_files: BTreeMap<String, IndexEntry>,
}

impl ResolvedRepo {
    pub fn api_base(&self) -> String {
        format!(
            "/api/repos/{}/{}",
            encode_segment(&self.owner),
            encode_segment(&self.slug)
        )
    }
}

fn strip_repo_suffix(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    trimmed
        .strip_suffix(".git")
        .or_else(|| trimmed.strip_suffix(".lp"))
        .unwrap_or(trimmed)
        .to_owned()
}

pub fn parse_target(raw: &str) -> Result<ParsedTarget> {
    let input = raw.trim();
    ensure!(!input.is_empty(), "Repository URL or owner/repo cannot be empty");

    if input.starts_with("http://") || input.starts_with("https://") {
        let url = reqwest::Url::parse(input)
            .with_context(|| format!("Invalid repository URL: {input}"))?;
        let host = url.host_str().context("Repository URL is missing a host")?;
        let origin = match url.port() {
            Some(port) => format!("{}://{host}:{port}", url.scheme()),
            None => format!("{}://{host}", url.scheme()),
        };
        let segments: Vec<&str> = url
            .path_segments()
            .map(|it| it.filter(|s| !s.is_empty()).collect())
            .unwrap_or_default();

        if segments.len() >= 2 {
            return Ok(ParsedTarget {
                server: Some(origin),
                owner: Some(segments[0].to_owned()),
                slug: strip_repo_suffix(segments[1]),
            });
        }
        bail!(
            "Invalid repository URL '{input}'. Expected format: https://<server>/<owner>/<repo>"
        );
    }

    let cleaned = input.trim_matches('/');
    let parts: Vec<&str> = cleaned.split('/').filter(|s| !s.is_empty()).collect();
    match parts.as_slice() {
        [owner, slug] => Ok(ParsedTarget {
            server: None,
            owner: Some((*owner).to_owned()),
            slug: strip_repo_suffix(slug),
        }),
        [slug] => Ok(ParsedTarget {
            server: None,
            owner: None,
            slug: strip_repo_suffix(slug),
        }),
        _ => bail!(
            "Invalid repository reference '{input}'. Use https://<server>/<owner>/<repo>, <owner>/<repo>, or <repo-slug>."
        ),
    }
}

pub fn build_remote_entry(input: &str, default_server: &str, default_owner: Option<&str>) -> Result<RemoteEntry> {
    let parsed = parse_target(input)?;
    let server = parsed
        .server
        .unwrap_or_else(|| default_server.trim_end_matches('/').to_owned());
    let owner = parsed
        .owner
        .or_else(|| default_owner.map(str::to_owned))
        .context("Specify <owner>/<repo> or full URL https://<server>/<owner>/<repo>")?;
    let slug = parsed.slug;
    let url = format!("{server}/{owner}/{slug}");
    Ok(RemoteEntry {
        url,
        server,
        owner,
        slug,
        repo_id: String::new(),
    })
}

async fn resolve_owner_for_server(context: &Context, server: &str) -> Result<String> {
    if let Some(username) = context.config.active_username(server) {
        return Ok(username.to_owned());
    }
    let res = client::response(
        context
            .request_on_server(server, Method::GET, "/api/auth/whoami")?
            .send()
            .await?,
    )
    .await?;
    let info: Value = res.json().await?;
    info["username"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .context("Could not determine username; specify <owner>/<repo> explicitly")
}

/// Resolve (server, owner, slug) from an optional repo argument OR current directory's `.lapassion/config.json`.
pub async fn resolve_repo_ref(context: &Context, explicit: Option<&str>) -> Result<RepoRef> {
    if let Some(raw) = explicit.map(str::trim).filter(|s| !s.is_empty()) {
        if let Ok(cwd) = std::env::current_dir()
            && let Some(root) = find_repo_root(&cwd)
            && let Ok(Some(cfg)) = load_config(&root)
            && let Some(entry) = cfg.remotes.get(raw)
        {
            return Ok(RepoRef {
                server: entry.server.trim_end_matches('/').to_owned(),
                owner: entry.owner.clone(),
                slug: entry.slug.clone(),
            });
        }
        let parsed = parse_target(raw)?;
        let server = parsed
            .server
            .unwrap_or_else(|| context.server.trim_end_matches('/').to_owned());
        let owner = match parsed.owner {
            Some(o) => o,
            None => resolve_owner_for_server(context, &server).await?,
        };
        return Ok(RepoRef {
            server,
            owner,
            slug: parsed.slug,
        });
    }

    let cwd = std::env::current_dir()?;
    let root = find_repo_root(&cwd).context(
        "Not inside a lapassion repository. Pass <owner>/<repo> or run from a cloned repo.",
    )?;
    let cfg = load_config(&root)?.unwrap_or_default();
    let entry = cfg
        .remotes
        .get(&cfg.default_remote)
        .or_else(|| cfg.remotes.values().next())
        .context("No remote configured in .lapassion/config.json. Pass <owner>/<repo> explicitly.")?;
    ensure!(
        !entry.owner.is_empty() && !entry.slug.is_empty(),
        "Remote entry is missing owner/slug; update it with 'lapassion remote set-url'."
    );
    Ok(RepoRef {
        server: entry.server.trim_end_matches('/').to_owned(),
        owner: entry.owner.clone(),
        slug: entry.slug.clone(),
    })
}

fn parse_remote_files(files_val: &Value) -> BTreeMap<String, IndexEntry> {
    let mut map = BTreeMap::new();
    if let Some(arr) = files_val.as_array() {
        for item in arr {
            if let (Some(rel), Some(sha)) = (
                item["rel_path"].as_str(),
                item["sha256"].as_str(),
            ) {
                map.insert(
                    rel.to_owned(),
                    IndexEntry {
                        sha256: sha.to_owned(),
                        size_bytes: item["size_bytes"].as_u64().unwrap_or(0),
                    },
                );
            }
        }
    }
    map
}

pub async fn resolve_repo_from_str(
    context: &Context,
    raw_target: &str,
    repo_config: Option<&RepoConfig>,
    git_ref: Option<&str>,
) -> Result<(String, ResolvedRepo)> {
    if let Some(cfg) = repo_config
        && let Some(entry) = cfg.remotes.get(raw_target)
    {
        let resolved = fetch_repo_info(
            context,
            entry.server.trim_end_matches('/'),
            &entry.owner,
            &entry.slug,
            git_ref,
        )
        .await?;
        return Ok((raw_target.to_owned(), resolved));
    }

    let parsed = parse_target(raw_target)?;
    let server = parsed
        .server
        .unwrap_or_else(|| context.server.trim_end_matches('/').to_owned());
    let owner = match parsed.owner {
        Some(o) => o,
        None => resolve_owner_for_server(context, &server).await?,
    };
    let resolved = fetch_repo_info(context, &server, &owner, &parsed.slug, git_ref).await?;
    Ok((raw_target.to_owned(), resolved))
}

async fn fetch_repo_info(
    context: &Context,
    server: &str,
    owner: &str,
    slug: &str,
    git_ref: Option<&str>,
) -> Result<ResolvedRepo> {
    let mut endpoint = format!(
        "/api/repos/{}/{}",
        encode_segment(owner),
        encode_segment(slug)
    );
    if let Some(r) = git_ref.map(str::trim).filter(|s| !s.is_empty()) {
        endpoint.push_str(&format!("?ref={}", encode_segment(r)));
    }
    let res = client::response(
        context
            .request_optional_auth_on_server(server, Method::GET, &endpoint)
            .send()
            .await?,
    )
    .await?;
    let body: Value = res.json().await?;
    let repo_obj = &body["repo"];
    let repo_id = repo_obj["id"]
        .as_str()
        .context("Missing repo id in server response")?
        .to_owned();
    let resolved_slug = body["slug"]
        .as_str()
        .or_else(|| repo_obj["slug"].as_str())
        .unwrap_or(slug)
        .to_owned();
    let owner_name = body["owner"]
        .as_str()
        .or_else(|| repo_obj["owner_username"].as_str())
        .unwrap_or(owner)
        .to_owned();
    let visibility = repo_obj["visibility"]
        .as_str()
        .unwrap_or("private")
        .to_owned();
    let your_role = body["your_role"].as_str().map(str::to_owned);
    let remote_files = parse_remote_files(&body["files"]);
    let url = format!("{server}/{owner_name}/{resolved_slug}");

    Ok(ResolvedRepo {
        server: server.to_owned(),
        owner: owner_name,
        slug: resolved_slug,
        repo_id,
        visibility,
        url,
        your_role,
        remote_files,
    })
}

pub fn to_remote_entry(repo: &ResolvedRepo) -> RemoteEntry {
    RemoteEntry {
        url: repo.url.clone(),
        server: repo.server.clone(),
        owner: repo.owner.clone(),
        slug: repo.slug.clone(),
        repo_id: repo.repo_id.clone(),
    }
}
