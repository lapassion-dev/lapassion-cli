use anyhow::{Context, Result};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

pub fn files(root: &Path) -> Result<Vec<PathBuf>> {
    let canon_root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let mut regular_files = BTreeSet::new();
    let mut symlinks = BTreeSet::new();
    let walk = ignore::WalkBuilder::new(root)
        .hidden(false)
        .ignore(false)
        .git_ignore(true)
        .git_exclude(true)
        .git_global(false)
        .require_git(false)
        .follow_links(false)
        .filter_entry(|entry| entry.file_name() != ".git")
        .build();
    for entry in walk {
        let entry = entry?;
        if entry.path() == root {
            continue;
        }
        let Some(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_file() || ft.is_symlink() {
            let relative = entry.path().strip_prefix(root)?.to_path_buf();
            if relative.to_str().is_none() {
                continue;
            }
            if ft.is_symlink() {
                symlinks.insert(relative);
            } else {
                regular_files.insert(relative);
            }
        }
    }
    let mut paths = regular_files.clone();
    let mut skipped_links = 0usize;
    for path in symlinks {
        let full = root.join(&path);
        let Ok(link_target) = std::fs::read_link(&full) else {
            skipped_links += 1;
            continue;
        };
        if link_target.is_absolute() {
            skipped_links += 1;
            continue;
        }
        let Ok(resolved) = full.canonicalize() else {
            skipped_links += 1;
            continue;
        };
        let Ok(target_rel) = resolved.strip_prefix(&canon_root) else {
            skipped_links += 1;
            continue;
        };
        let target_included = regular_files.contains(target_rel)
            || regular_files.iter().any(|f| f.starts_with(target_rel));
        if target_included {
            paths.insert(path);
        } else {
            skipped_links += 1;
        }
    }
    if skipped_links > 0 {
        eprintln!("Skipped {skipped_links} broken, ignored, or external symlink(s)");
    }
    Ok(paths.into_iter().collect())
}

pub async fn body(
    root: PathBuf,
) -> Result<(reqwest::Body, tokio::task::JoinHandle<Result<usize>>)> {
    let selected = tokio::task::spawn_blocking({
        let root = root.clone();
        move || files(&root)
    })
    .await??;
    println!(
        "Uploading {} files (Git metadata and ignored files excluded)…",
        selected.len()
    );
    let (reader, writer) = tokio::io::duplex(64 * 1024);
    let task = tokio::task::spawn_blocking(move || {
        let encoder = flate2::write::GzEncoder::new(
            tokio_util::io::SyncIoBridge::new(writer),
            flate2::Compression::fast(),
        );
        let mut archive = tar::Builder::new(encoder);
        archive.sparse(false);
        archive.follow_symlinks(false);
        for relative in &selected {
            let tar_name = relative.to_string_lossy().replace('\\', "/");
            archive
                .append_path_with_name(root.join(relative), tar_name)
                .with_context(|| format!("Uploading {}", relative.display()))?;
        }
        archive.into_inner()?.finish()?;
        Ok(selected.len())
    });
    Ok((
        reqwest::Body::wrap_stream(tokio_util::io::ReaderStream::new(reader)),
        task,
    ))
}
