use super::archive_ops::{
    ensure_repo_saved, pack_selected_zip, resolve_target_for_sync, resolve_work_root,
};
use super::store::{load_index, save_config, scan_working_tree};
use crate::args::{CommitArgs, PushArgs};
use crate::client;
use crate::commands::Context;
use anyhow::{Result, bail};
use reqwest::Method;
use serde_json::{Value, json};

pub async fn commit_repo(context: &Context, args: CommitArgs) -> Result<()> {
    let msg = args.message.trim();
    if msg.is_empty() {
        bail!("Commit message cannot be empty");
    }
    let (root, cfg_opt) = resolve_work_root(&args.dir, false)?;
    let mut cfg = cfg_opt.unwrap_or_default();
    cfg.pending_message = Some(msg.to_owned());
    save_config(&root, &cfg)?;

    if args.push {
        return push_repo(
            context,
            PushArgs {
                remote: None,
                message: Some(msg.to_owned()),
                branch: None,
                dir: root,
                force: false,
                prune: false,
                no_delete: false,
            },
        )
        .await;
    }

    if context.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "branch": cfg.active_branch(),
                "pending_message": msg,
            }))?
        );
    } else {
        println!(
            "Recorded commit message on branch '{}': {msg}\nRun 'lapassion push' to publish this commit.",
            cfg.active_branch()
        );
    }
    Ok(())
}

pub async fn push_repo(context: &Context, args: PushArgs) -> Result<()> {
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
    let commit_message = args
        .message
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| cfg_opt.as_ref().and_then(|c| c.pending_message.clone()));

    let (remote_name, repo) =
        resolve_target_for_sync(context, args.remote.as_deref(), cfg_opt.as_ref(), Some(&branch))
            .await?;

    let root_for_scan = root.clone();
    let local_files =
        tokio::task::spawn_blocking(move || scan_working_tree(&root_for_scan)).await??;
    let index = load_index(&root)?;

    if !args.force && !args.prune {
        let mut conflicts = Vec::new();
        for (path, remote_entry) in &repo.remote_files {
            let index_sha = index.files.get(path).map(|e| e.sha256.as_str());
            let local_sha = local_files.get(path).map(|e| e.sha256.as_str());
            if index_sha != Some(remote_entry.sha256.as_str())
                && local_sha != Some(remote_entry.sha256.as_str())
            {
                conflicts.push(path.clone());
            }
        }
        if !conflicts.is_empty() {
            let sample = conflicts
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ");
            bail!(
                "! [rejected] Remote '{}' [{branch}] contains {} file(s) changed since your last pull ({sample}).\n\
                 Hint: Run 'lapassion pull' first, or pass '--force' to overwrite.",
                repo.url,
                conflicts.len()
            );
        }
    }

    let to_upload: Vec<String> = local_files
        .iter()
        .filter(|(p, entry)| {
            repo.remote_files
                .get(*p)
                .is_none_or(|r| r.sha256 != entry.sha256)
        })
        .map(|(p, _)| p.clone())
        .collect();

    let to_delete: Vec<String> = if args.prune {
        repo.remote_files
            .keys()
            .filter(|p| !local_files.contains_key(*p))
            .cloned()
            .collect()
    } else if !args.no_delete {
        index
            .files
            .keys()
            .filter(|p| !local_files.contains_key(*p) && repo.remote_files.contains_key(*p))
            .cloned()
            .collect()
    } else {
        Vec::new()
    };

    if to_upload.is_empty() && to_delete.is_empty() {
        if let Some(cfg) = cfg_opt.as_mut() {
            cfg.pending_message = None;
        }
        ensure_repo_saved(&root, &mut cfg_opt, remote_name.as_deref(), &repo, &repo.remote_files)?;
        if context.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({
                    "url": repo.url,
                    "branch": branch,
                    "files_uploaded": 0,
                    "files_removed": 0,
                    "total_files": repo.remote_files.len(),
                    "up_to_date": true,
                }))?
            );
        } else {
            println!("Everything up-to-date");
        }
        return Ok(());
    }

    let api_base = repo.api_base();
    let (commit_val, uploaded_count, removed_count, final_total_files, final_total_bytes) =
        if !to_upload.is_empty() {
            let upload_paths = to_upload.clone();
            let root_clone = root.clone();
            let zip_bytes =
                tokio::task::spawn_blocking(move || pack_selected_zip(&root_clone, &upload_paths))
                    .await??;
            let endpoint = if args.prune {
                format!("{api_base}/files/push?prune=true")
            } else {
                format!("{api_base}/files/push")
            };
            let mut req = context
                .request_on_server(&repo.server, Method::POST, &endpoint)?
                .header("Content-Type", "application/zip")
                .header("X-Branch", &branch);
            if let Some(msg) = commit_message.as_deref() {
                req = req.header("X-Commit-Message", msg);
            }
            if !to_delete.is_empty() && !args.prune {
                req = req.header("X-Delete-Paths", serde_json::to_string(&to_delete)?);
            }
            let res = client::response(req.body(zip_bytes).send().await?).await?;
            let body: Value = res.json().await?;
            (
                body["commit"].clone(),
                body["files_uploaded"].as_u64().unwrap_or(to_upload.len() as u64) as usize,
                body["files_removed"].as_u64().unwrap_or(to_delete.len() as u64) as usize,
                body["total_files"].as_u64().unwrap_or(0) as usize,
                body["total_bytes"].as_i64().unwrap_or(0),
            )
        } else {
            // Deletion-only atomic commit
            let res = client::response(
                context
                    .request_on_server(&repo.server, Method::POST, &format!("{api_base}/commits"))?
                    .json(&json!({
                        "branch": branch,
                        "message": commit_message,
                        "files": [],
                        "delete_paths": to_delete,
                    }))
                    .send()
                    .await?,
            )
            .await?;
            let body: Value = res.json().await?;
            let remaining = repo.remote_files.len().saturating_sub(to_delete.len());
            (body["commit"].clone(), 0, to_delete.len(), remaining, 0)
        };

    let mut new_index_files = repo.remote_files.clone();
    for p in &to_upload {
        if let Some(entry) = local_files.get(p) {
            new_index_files.insert(p.clone(), entry.clone());
        }
    }
    for p in &to_delete {
        new_index_files.remove(p);
    }
    if let Some(cfg) = cfg_opt.as_mut() {
        cfg.branch = branch.clone();
        cfg.pending_message = None;
    }
    ensure_repo_saved(&root, &mut cfg_opt, remote_name.as_deref(), &repo, &new_index_files)?;

    if context.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "url": repo.url,
                "branch": branch,
                "commit": commit_val,
                "files_uploaded": uploaded_count,
                "files_removed": removed_count,
                "total_files": final_total_files,
                "total_bytes": final_total_bytes,
            }))?
        );
    } else {
        println!("To {} [{branch}]", repo.url);
        if let Some(short) = commit_val["short_sha"].as_str() {
            println!(
                "   [{branch} {short}] {} (+{} / -{})",
                commit_val["title"].as_str().unwrap_or(""),
                commit_val["additions"].as_i64().unwrap_or(0),
                commit_val["deletions"].as_i64().unwrap_or(0)
            );
        }
        println!(
            "   uploaded {uploaded_count} file(s), removed {removed_count} file(s) (total {final_total_files} file(s))"
        );
    }
    Ok(())
}
