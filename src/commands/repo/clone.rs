use super::archive_ops::unpack_zip_filtered;
use super::store::{RepoConfig, RepoIndex, encode_segment, save_config, save_index};
use super::target::{resolve_repo_from_str, to_remote_entry};
use crate::args::CloneArgs;
use crate::client;
use crate::commands::Context;
use anyhow::{Result, bail};
use reqwest::Method;
use serde_json::json;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub async fn clone_repo(context: &Context, args: CloneArgs) -> Result<()> {
    let branch_ref = args.branch.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let (_, repo) = resolve_repo_from_str(context, &args.url, None, branch_ref).await?;
    let active_branch = branch_ref.unwrap_or("main").to_owned();
    let dest = args.dir.unwrap_or_else(|| PathBuf::from(&repo.slug));

    if dest.exists() {
        let is_non_empty = std::fs::read_dir(&dest)
            .map(|mut rd| rd.next().is_some())
            .unwrap_or(false);
        if is_non_empty {
            bail!(
                "Destination path '{}' already exists and is not an empty directory.",
                dest.display()
            );
        }
    }
    if !context.json {
        println!("Cloning into '{}'...", dest.display());
    }

    std::fs::create_dir_all(&dest)?;
    let abs_dest = dest.canonicalize()?;

    let count = if repo.remote_files.is_empty() {
        if !context.json {
            println!("warning: You appear to have cloned an empty repository.");
        }
        0usize
    } else {
        let mut zip_path = format!("{}/files/download.zip", repo.api_base());
        if let Some(b) = branch_ref {
            zip_path.push_str(&format!("?ref={}", encode_segment(b)));
        }
        let zip_res = client::response(
            context
                .request_optional_auth_on_server(&repo.server, Method::GET, &zip_path)
                .send()
                .await?,
        )
        .await?;
        let bytes = zip_res.bytes().await?;
        let dest_clone = abs_dest.clone();
        tokio::task::spawn_blocking(move || unpack_zip_filtered(&bytes, &dest_clone, None))
            .await??
    };

    let mut cfg = RepoConfig {
        default_remote: args.origin.clone(),
        branch: active_branch.clone(),
        pending_message: None,
        remotes: BTreeMap::new(),
    };
    cfg.remotes.insert(args.origin.clone(), to_remote_entry(&repo));
    save_config(&abs_dest, &cfg)?;
    save_index(
        &abs_dest,
        &RepoIndex {
            files: repo.remote_files.clone(),
        },
    )?;

    if context.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "url": repo.url,
                "owner": repo.owner,
                "slug": repo.slug,
                "repo_id": repo.repo_id,
                "branch": active_branch,
                "visibility": repo.visibility,
                "role": repo.your_role,
                "remote": args.origin,
                "dir": abs_dest.display().to_string(),
                "files_cloned": count,
            }))?
        );
    } else {
        println!(
            "Cloned {} [{}] ({count} file(s)) into {}",
            repo.url,
            active_branch,
            abs_dest.display()
        );
    }
    Ok(())
}
