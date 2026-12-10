mod archive_ops;
mod clone;
mod pull;
mod push;
mod sha256;
mod store;
mod target;

pub use clone::clone_repo;
pub use pull::pull_repo;
pub use push::{commit_repo, push_repo};
pub use store::{
    compute_local_diff, encode_rel_path, encode_segment, find_repo_root, load_config, load_index,
    save_config, scan_working_tree,
};
pub use target::{resolve_repo_from_str, resolve_repo_ref};

use crate::args::{InitArgs, RemoteAction, RemoteArgs, StatusArgs};
use crate::commands::Context;
use anyhow::{Context as _, Result, bail};
use serde_json::json;
use store::{REPO_DIR, RepoConfig, RepoIndex, save_index};
use target::build_remote_entry;

pub fn init_repo(context: &Context, args: InitArgs) -> Result<()> {
    let dir = args.dir.unwrap_or_else(|| std::path::PathBuf::from("."));
    std::fs::create_dir_all(&dir)?;
    let root = dir.canonicalize()?;
    let existed = load_config(&root)?.is_some();
    if !existed {
        save_config(&root, &RepoConfig::default())?;
        save_index(&root, &RepoIndex::default())?;
    }
    if context.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "dir": root.display().to_string(),
                "reinitialized": existed,
            }))?
        );
    } else if existed {
        println!(
            "Reinitialized existing La Passion repository in {}/{REPO_DIR}/",
            root.display()
        );
    } else {
        println!(
            "Initialized empty La Passion repository in {}/{REPO_DIR}/",
            root.display()
        );
    }
    Ok(())
}

pub async fn status_repo(context: &Context, args: StatusArgs) -> Result<()> {
    let abs = args
        .dir
        .canonicalize()
        .with_context(|| format!("Opening directory {}", args.dir.display()))?;
    let Some(root) = find_repo_root(&abs) else {
        bail!(
            "Not a lapassion repository (or any parent directory): {REPO_DIR}\n\
             Tip: Use 'lapassion clone <url>' or 'lapassion init'."
        );
    };
    let cfg = load_config(&root)?.unwrap_or_default();
    let index = load_index(&root)?;
    let root_for_scan = root.clone();
    let local = tokio::task::spawn_blocking(move || scan_working_tree(&root_for_scan)).await??;
    let diff = compute_local_diff(&local, &index);

    let active_remote = cfg
        .remotes
        .get(&cfg.default_remote)
        .or_else(|| cfg.remotes.values().next());

    let mut remote_behind = Vec::new();
    let mut remote_deleted = Vec::new();
    if args.remote
        && let Some(rem) = active_remote
    {
        let (_, resolved) =
            resolve_repo_from_str(context, &rem.url, Some(&cfg), Some(cfg.active_branch())).await?;
        for (path, entry) in &resolved.remote_files {
            if index.files.get(path).is_none_or(|i| i.sha256 != entry.sha256) {
                remote_behind.push(path.clone());
            }
        }
        for path in index.files.keys() {
            if !resolved.remote_files.contains_key(path) {
                remote_deleted.push(path.clone());
            }
        }
    }

    if context.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "root": root.display().to_string(),
                "remote": active_remote.map(|r| &r.url),
                "clean": diff.is_clean(),
                "added": diff.added,
                "modified": diff.modified,
                "deleted": diff.deleted,
                "remote_updated": remote_behind,
                "remote_deleted": remote_deleted,
            }))?
        );
        return Ok(());
    }

    if args.short {
        for p in &diff.modified {
            println!(" M {p}");
        }
        for p in &diff.added {
            println!("?? {p}");
        }
        for p in &diff.deleted {
            println!(" D {p}");
        }
        return Ok(());
    }

    match active_remote {
        Some(r) => println!(
            "On branch {} · remote {} ({})",
            cfg.active_branch(),
            cfg.default_remote,
            r.url
        ),
        None => println!(
            "On branch {} · no remote configured (run 'lapassion remote add origin <url>')",
            cfg.active_branch()
        ),
    }
    if let Some(pending) = cfg.pending_message.as_deref() {
        println!("Pending commit message: \"{pending}\"");
    }
    if args.remote && (!remote_behind.is_empty() || !remote_deleted.is_empty()) {
        println!(
            "Remote has {} updated and {} removed file(s). Run 'lapassion pull' to sync.",
            remote_behind.len(),
            remote_deleted.len()
        );
    }
    if diff.is_clean() {
        println!("nothing to push, working tree clean");
    } else {
        if !diff.modified.is_empty() || !diff.deleted.is_empty() {
            println!("\nChanges to be pushed:");
            for p in &diff.modified {
                println!("  modified:   {p}");
            }
            for p in &diff.deleted {
                println!("  deleted:    {p}");
            }
        }
        if !diff.added.is_empty() {
            println!("\nUntracked / new files (included on next push):");
            for p in &diff.added {
                println!("  new file:   {p}");
            }
        }
        println!("\nRun 'lapassion push' to upload changes.");
    }
    Ok(())
}

pub fn remote_cmd(context: &Context, args: RemoteArgs) -> Result<()> {
    let abs = args
        .dir
        .canonicalize()
        .with_context(|| format!("Opening directory {}", args.dir.display()))?;
    let Some(root) = find_repo_root(&abs) else {
        bail!(
            "Not a lapassion repository (or any parent directory): {REPO_DIR}\n\
             Run 'lapassion init' first."
        );
    };
    let mut cfg = load_config(&root)?.unwrap_or_default();
    let default_owner = context.config.active_username(&context.server);

    match args.command {
        None => {
            if context.json {
                println!("{}", serde_json::to_string_pretty(&cfg.remotes)?);
            } else {
                for (name, entry) in &cfg.remotes {
                    if args.verbose {
                        println!("{name}\t{} (fetch)", entry.url);
                        println!("{name}\t{} (push)", entry.url);
                    } else {
                        println!("{name}");
                    }
                }
            }
        }
        Some(RemoteAction::Add { name, url }) => {
            if cfg.remotes.contains_key(&name) {
                bail!("error: remote '{name}' already exists.");
            }
            let entry = build_remote_entry(&url, &context.server, default_owner)?;
            let display_url = entry.url.clone();
            if cfg.remotes.is_empty() {
                cfg.default_remote = name.clone();
            }
            cfg.remotes.insert(name.clone(), entry);
            save_config(&root, &cfg)?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&cfg.remotes[&name])?);
            } else {
                println!("Added remote '{name}' → {display_url}");
            }
        }
        Some(RemoteAction::SetUrl { name, url }) => {
            if !cfg.remotes.contains_key(&name) {
                bail!("error: No such remote '{name}'");
            }
            let entry = build_remote_entry(&url, &context.server, default_owner)?;
            let display_url = entry.url.clone();
            cfg.remotes.insert(name.clone(), entry);
            save_config(&root, &cfg)?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&cfg.remotes[&name])?);
            } else {
                println!("Updated remote '{name}' → {display_url}");
            }
        }
        Some(RemoteAction::GetUrl { name }) => {
            let entry = cfg
                .remotes
                .get(&name)
                .with_context(|| format!("error: No such remote '{name}'"))?;
            println!("{}", entry.url);
        }
        Some(RemoteAction::Remove { name }) => {
            if cfg.remotes.remove(&name).is_none() {
                bail!("error: No such remote '{name}'");
            }
            if cfg.default_remote == name {
                cfg.default_remote = cfg
                    .remotes
                    .keys()
                    .next()
                    .cloned()
                    .unwrap_or_else(|| "origin".to_owned());
            }
            save_config(&root, &cfg)?;
            if !context.json {
                println!("Removed remote '{name}'.");
            }
        }
    }
    Ok(())
}
