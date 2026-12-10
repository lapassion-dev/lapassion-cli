use super::sha256::Sha256;
use crate::archive;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Read;
use std::path::{Path, PathBuf};

pub const REPO_DIR: &str = ".lapassion";
pub const CONFIG_FILE: &str = "config.json";
pub const INDEX_FILE: &str = "index.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteEntry {
    pub url: String,
    pub server: String,
    #[serde(default)]
    pub owner: String,
    pub slug: String,
    #[serde(default, alias = "game_id")]
    pub repo_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoConfig {
    #[serde(default = "default_origin")]
    pub default_remote: String,
    #[serde(default = "default_branch")]
    pub branch: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_message: Option<String>,
    #[serde(default)]
    pub remotes: BTreeMap<String, RemoteEntry>,
}

fn default_origin() -> String {
    "origin".to_owned()
}

fn default_branch() -> String {
    "main".to_owned()
}

impl Default for RepoConfig {
    fn default() -> Self {
        Self {
            default_remote: default_origin(),
            branch: default_branch(),
            pending_message: None,
            remotes: BTreeMap::new(),
        }
    }
}

impl RepoConfig {
    pub fn active_branch(&self) -> &str {
        let b = self.branch.trim();
        if b.is_empty() { "main" } else { b }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndexEntry {
    pub sha256: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RepoIndex {
    #[serde(default)]
    pub files: BTreeMap<String, IndexEntry>,
}

pub struct LocalDiff {
    pub added: Vec<String>,
    pub modified: Vec<String>,
    pub deleted: Vec<String>,
}

impl LocalDiff {
    pub fn is_clean(&self) -> bool {
        self.added.is_empty() && self.modified.is_empty() && self.deleted.is_empty()
    }
}

pub fn find_repo_root(start: &Path) -> Option<PathBuf> {
    let mut cur = start.canonicalize().ok()?;
    if cur.is_file() {
        cur = cur.parent()?.to_path_buf();
    }
    loop {
        if cur.join(REPO_DIR).join(CONFIG_FILE).is_file() {
            return Some(cur);
        }
        if !cur.pop() {
            return None;
        }
    }
}

pub fn load_config(root: &Path) -> Result<Option<RepoConfig>> {
    let path = root.join(REPO_DIR).join(CONFIG_FILE);
    if !path.is_file() {
        return Ok(None);
    }
    let raw = std::fs::read_to_string(&path)
        .with_context(|| format!("Reading {}", path.display()))?;
    let cfg: RepoConfig = serde_json::from_str(&raw)
        .with_context(|| format!("Parsing {}", path.display()))?;
    Ok(Some(cfg))
}

pub fn save_config(root: &Path, config: &RepoConfig) -> Result<()> {
    let dir = root.join(REPO_DIR);
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(CONFIG_FILE);
    std::fs::write(&path, serde_json::to_vec_pretty(config)?)
        .with_context(|| format!("Writing {}", path.display()))?;
    Ok(())
}

pub fn load_index(root: &Path) -> Result<RepoIndex> {
    let path = root.join(REPO_DIR).join(INDEX_FILE);
    if !path.is_file() {
        return Ok(RepoIndex::default());
    }
    let raw = std::fs::read_to_string(&path)
        .with_context(|| format!("Reading {}", path.display()))?;
    let idx: RepoIndex =
        serde_json::from_str(&raw).with_context(|| format!("Parsing {}", path.display()))?;
    Ok(idx)
}

pub fn save_index(root: &Path, index: &RepoIndex) -> Result<()> {
    let dir = root.join(REPO_DIR);
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(INDEX_FILE);
    std::fs::write(&path, serde_json::to_vec_pretty(index)?)
        .with_context(|| format!("Writing {}", path.display()))?;
    Ok(())
}

pub fn sha256_file(path: &Path) -> Result<IndexEntry> {
    let mut file = std::fs::File::open(path)
        .with_context(|| format!("Reading {}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut size = 0u64;
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        size += n as u64;
        hasher.update(&buf[..n]);
    }
    Ok(IndexEntry {
        sha256: hasher.finalize_hex(),
        size_bytes: size,
    })
}

pub fn scan_working_tree(root: &Path) -> Result<BTreeMap<String, IndexEntry>> {
    let selected = archive::files(root)?;
    let mut map = BTreeMap::new();
    for rel in selected {
        let rel_str = rel.to_string_lossy().replace('\\', "/");
        if rel_str.starts_with(".lapassion/") || rel_str == REPO_DIR {
            continue;
        }
        let full = root.join(&rel);
        if !full.is_file() {
            continue;
        }
        map.insert(rel_str, sha256_file(&full)?);
    }
    Ok(map)
}

pub fn compute_local_diff(
    local: &BTreeMap<String, IndexEntry>,
    index: &RepoIndex,
) -> LocalDiff {
    let mut added = Vec::new();
    let mut modified = Vec::new();
    let mut deleted = Vec::new();

    for (path, entry) in local {
        match index.files.get(path) {
            None => added.push(path.clone()),
            Some(prev) if prev.sha256 != entry.sha256 => modified.push(path.clone()),
            Some(_) => {}
        }
    }
    for path in index.files.keys() {
        if !local.contains_key(path) {
            deleted.push(path.clone());
        }
    }
    LocalDiff {
        added,
        modified,
        deleted,
    }
}

pub fn encode_rel_path(rel: &str) -> String {
    rel.split('/')
        .map(encode_segment)
        .collect::<Vec<_>>()
        .join("/")
}

pub fn encode_segment(seg: &str) -> String {
    let mut out = String::with_capacity(seg.len());
    for b in seg.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            let _ = write!(&mut out, "%{b:02X}");
        }
    }
    out
}
