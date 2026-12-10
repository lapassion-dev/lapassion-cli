use super::archive_ops::{
    ensure_repo_saved, remove_file_and_empty_parents, resolve_target_for_sync, resolve_work_root,
    unpack_zip_filtered,
};
use super::store::{encode_rel_path, encode_segment, load_index, scan_working_tree};
use crate::args::PullArgs;
use crate::client;
use crate::commands::Context;
use anyhow::{Result, bail};
use reqwest::Method;
use serde_json::json;
use std::collections::BTreeSet;

pub async fn pull_repo(context: &Context, args: PullArgs) -> Result<()> {
    if args.remote.is_some() && !args.dir.exists() {
        std::fs::create_dir_all(&args.dir)?;
    }
    let (root, mut cfg_opt) = resolve_work_root(&args.dir, args.remote.is_some())?;
    let branch = args
        .branch
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| {
            cfg_opt
                .as_ref()
                .map(|c| c.active_branch().to_owned())
                .unwrap_or_else(|| "main".to_owned())
        });
    let (remote_name, repo) =
        resolve_target_for_sync(context, args.remote.as_deref(), cfg_opt.as_ref(), Some(&branch))
            .await?;

    let root_for_scan = root.clone();
    let local_files =
        tokio::task::spawn_blocking(move || scan_working_tree(&root_for_scan)).await??;
    let index = load_index(&root)?;

    let to_download: BTreeSet<String> = repo
        .remote_files
        .iter()
        .filter(|(p, r)| local_files.get(*p).is_none_or(|l| l.sha256 != r.sha256))
        .map(|(p, _)| p.clone())
        .collect();

    let to_remove: Vec<String> = index
        .files
        .keys()
        .filter(|p| !repo.remote_files.contains_key(*p) && local_files.contains_key(*p))
        .cloned()
        .collect();

    if to_download.is_empty() && to_remove.is_empty() {
        if let Some(cfg) = cfg_opt.as_mut() {
            cfg.branch = branch.clone();
        }
        ensure_repo_saved(&root, &mut cfg_opt, remote_name.as_deref(), &repo, &repo.remote_files)?;
        if context.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({
                    "url": repo.url,
                    "branch": branch,
                    "dir": root.display().to_string(),
                    "files_pulled": 0,
                    "files_removed": 0,
                    "up_to_date": true,
                }))?
            );
        } else {
            println!("Already up to date.");
        }
        return Ok(());
    }

    if !args.force {
        let mut dirty = Vec::new();
        for p in to_download.iter().chain(to_remove.iter()) {
            if let (Some(local_e), Some(idx_e)) = (local_files.get(p), index.files.get(p))
                && local_e.sha256 != idx_e.sha256
            {
                dirty.push(p.clone());
            }
        }
        if !dirty.is_empty() {
            bail!(
                "error: Your local changes to the following files would be overwritten by pull:\n  {}\n\
                 Push your changes or pass '--force' to overwrite them.",
                dirty.join("\n  ")
            );
        }
    }

    let api_base = repo.api_base();
    let ref_qs = format!("?ref={}", encode_segment(&branch));
    let mut pulled = 0usize;
    if !to_download.is_empty() {
        if to_download.len() <= 4 && !index.files.is_empty() {
            for rel in &to_download {
                let endpoint = format!("{api_base}/files/raw/{}{ref_qs}", encode_rel_path(rel));
                let res = client::response(
                    context
                        .request_optional_auth_on_server(&repo.server, Method::GET, &endpoint)
                        .send()
                        .await?,
                )
                .await?;
                let bytes = res.bytes().await?;
                let out_path = root.join(rel);
                if let Some(parent) = out_path.parent() {
                    tokio::fs::create_dir_all(parent).await?;
                }
                tokio::fs::write(&out_path, &bytes).await?;
                pulled += 1;
            }
        } else {
            let zip_res = client::response(
                context
                    .request_optional_auth_on_server(
                        &repo.server,
                        Method::GET,
                        &format!("{api_base}/files/download.zip{ref_qs}"),
                    )
                    .send()
                    .await?,
            )
            .await?;
            let bytes = zip_res.bytes().await?;
            let root_clone = root.clone();
            let filter = to_download.clone();
            pulled = tokio::task::spawn_blocking(move || {
                unpack_zip_filtered(&bytes, &root_clone, Some(&filter))
            })
            .await??;
        }
    }

    let mut removed = 0usize;
    for rel in &to_remove {
        remove_file_and_empty_parents(&root, rel);
        removed += 1;
    }

    if let Some(cfg) = cfg_opt.as_mut() {
        cfg.branch = branch.clone();
    }
    ensure_repo_saved(&root, &mut cfg_opt, remote_name.as_deref(), &repo, &repo.remote_files)?;

    if context.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "url": repo.url,
                "branch": branch,
                "dir": root.display().to_string(),
                "files_pulled": pulled,
                "files_removed": removed,
            }))?
        );
    } else {
        println!("From {} [{branch}]", repo.url);
        println!("   updated {pulled} file(s), removed {removed} file(s)");
    }
    Ok(())
}
