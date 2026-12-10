use super::store::{
    IndexEntry, RepoConfig, RepoIndex, find_repo_root, load_config, save_config, save_index,
};
use super::target::{ResolvedRepo, resolve_repo_from_str, to_remote_entry};
use crate::commands::Context;
use anyhow::{Context as _, Result, bail};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;

pub fn pack_selected_zip(root: &Path, paths: &[String]) -> Result<Vec<u8>> {
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut cursor);
        let options = SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for rel in paths {
            let full = root.join(rel);
            if !full.is_file() {
                continue;
            }
            let bytes = std::fs::read(&full)
                .with_context(|| format!("Reading {}", full.display()))?;
            zip.start_file(rel, options)?;
            zip.write_all(&bytes)?;
        }
        zip.finish()?;
    }
    Ok(cursor.into_inner())
}

pub fn unpack_zip_filtered(
    bytes: &[u8],
    dest: &Path,
    only: Option<&BTreeSet<String>>,
) -> Result<usize> {
    std::fs::create_dir_all(dest)?;
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))?;
    let mut count = 0usize;
    for idx in 0..archive.len() {
        let mut entry = archive.by_index(idx)?;
        if entry.is_dir() {
            continue;
        }
        let rel = entry.name().replace('\\', "/");
        if rel.is_empty()
            || rel.starts_with('/')
            || rel.split('/').any(|p| p == ".." || p == ".git" || p == ".lapassion")
        {
            continue;
        }
        if let Some(filter) = only {
            if !filter.contains(&rel) {
                continue;
            }
        }
        let out_path = dest.join(&rel);
        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut out = std::fs::File::create(&out_path)?;
        let mut buf = Vec::new();
        entry.read_to_end(&mut buf)?;
        out.write_all(&buf)?;
        count += 1;
    }
    Ok(count)
}

pub fn remove_file_and_empty_parents(root: &Path, rel: &str) {
    let target = root.join(rel);
    let _ = std::fs::remove_file(&target);
    let mut cur = target.parent();
    while let Some(dir) = cur {
        if dir == root {
            break;
        }
        if std::fs::remove_dir(dir).is_err() {
            break;
        }
        cur = dir.parent();
    }
}

pub fn resolve_work_root(dir: &Path, allow_non_repo: bool) -> Result<(PathBuf, Option<RepoConfig>)> {
    let abs = dir
        .canonicalize()
        .with_context(|| format!("Opening directory {}", dir.display()))?;
    if let Some(repo_root) = find_repo_root(&abs) {
        let cfg = load_config(&repo_root)?;
        return Ok((repo_root, cfg));
    }
    if allow_non_repo {
        return Ok((abs, None));
    }
    bail!(
        "Not a lapassion repository (or any parent directory): .lapassion\n\
         Run 'lapassion clone <url>' or 'lapassion init && lapassion remote add origin <url>'."
    )
}

pub async fn resolve_target_for_sync(
    context: &Context,
    explicit_remote: Option<&str>,
    cfg: Option<&RepoConfig>,
    git_ref: Option<&str>,
) -> Result<(Option<String>, ResolvedRepo)> {
    let target_name = match explicit_remote.map(str::trim).filter(|s| !s.is_empty()) {
        Some(t) => t.to_owned(),
        None => match cfg {
            Some(c) if c.remotes.contains_key(&c.default_remote) => c.default_remote.clone(),
            Some(c) => c
                .remotes
                .keys()
                .next()
                .cloned()
                .context("No remote configured. Add one with: lapassion remote add origin <url>")?,
            None => bail!(
                "No remote configured. Specify a repo URL or run 'lapassion remote add origin <url>'."
            ),
        },
    };
    let is_named_remote = cfg.is_some_and(|c| c.remotes.contains_key(&target_name));
    let (_, repo) = resolve_repo_from_str(context, &target_name, cfg, git_ref).await?;
    Ok((is_named_remote.then_some(target_name), repo))
}

pub fn ensure_repo_saved(
    root: &Path,
    cfg_opt: &mut Option<RepoConfig>,
    remote_name: Option<&str>,
    repo: &ResolvedRepo,
    synced_files: &BTreeMap<String, IndexEntry>,
) -> Result<()> {
    let cfg = cfg_opt.get_or_insert_with(RepoConfig::default);
    let key = remote_name.unwrap_or(&cfg.default_remote).to_owned();
    cfg.remotes.insert(key, to_remote_entry(repo));
    save_config(root, cfg)?;
    save_index(
        root,
        &RepoIndex {
            files: synced_files.clone(),
        },
    )?;
    Ok(())
}
