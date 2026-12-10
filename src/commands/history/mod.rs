mod diff_cmd;
mod local_diff;

pub use diff_cmd::{diff_cmd, print_diffs};

use super::Context;
use super::repo::{
    encode_rel_path, encode_segment, find_repo_root, load_config, pull_repo, resolve_repo_ref,
    save_config,
};
use crate::args::{
    BlameArgs, BranchAction, BranchArgs, CheckoutArgs, LogArgs, PullArgs, ShowArgs, TagAction,
    TagArgs,
};
use crate::client;
use anyhow::{Context as _, Result};
use reqwest::Method;
use serde_json::{Value, json};

pub(super) fn detect_local_branch() -> Option<String> {
    let cwd = std::env::current_dir().ok()?;
    let root = find_repo_root(&cwd)?;
    let cfg = load_config(&root).ok()??;
    Some(cfg.active_branch().to_owned())
}

pub async fn log_cmd(context: &Context, args: LogArgs) -> Result<()> {
    let target = resolve_repo_ref(context, args.repo.as_deref()).await?;
    let mut query = vec![format!("limit={}", args.limit)];
    let ref_opt = args.git_ref.or_else(detect_local_branch);
    if let Some(r) = ref_opt.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        query.push(format!("ref={}", encode_segment(r)));
    }
    if let Some(p) = args.path.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        query.push(format!("path={}", encode_segment(p)));
    }
    let endpoint = format!("{}/commits?{}", target.api_base(), query.join("&"));
    let res = client::response(
        context
            .request_optional_auth_on_server(&target.server, Method::GET, &endpoint)
            .send()
            .await?,
    )
    .await?;
    let body: Value = res.json().await?;
    if context.json {
        println!("{}", serde_json::to_string_pretty(&body)?);
        return Ok(());
    }
    let commits = body["commits"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    if commits.is_empty() {
        println!("No commits yet on '{}'.", body["current_ref"].as_str().unwrap_or("main"));
        return Ok(());
    }
    for c in commits {
        let sha = c["sha"].as_str().unwrap_or("");
        let short = c["short_sha"].as_str().unwrap_or("");
        let author = c["author_username"].as_str().unwrap_or("");
        let date = c["created_at"].as_str().unwrap_or("");
        let title = c["title"].as_str().unwrap_or("");
        let add = c["additions"].as_i64().unwrap_or(0);
        let del = c["deletions"].as_i64().unwrap_or(0);
        if args.oneline {
            println!("{short}  {title}  (@{author}, +{add}/-{del})");
        } else {
            println!("commit {sha}");
            println!("Author: @{author}");
            println!("Date:   {date}");
            println!("Stats:  +{add} / -{del}");
            println!();
            for line in c["message"].as_str().unwrap_or(title).lines() {
                println!("    {line}");
            }
            println!();
        }
    }
    Ok(())
}

pub async fn show_cmd(context: &Context, args: ShowArgs) -> Result<()> {
    let target = resolve_repo_ref(context, args.repo.as_deref()).await?;
    let endpoint = format!("{}/commits/{}", target.api_base(), encode_segment(&args.sha));
    let res = client::response(
        context
            .request_optional_auth_on_server(&target.server, Method::GET, &endpoint)
            .send()
            .await?,
    )
    .await?;
    let body: Value = res.json().await?;
    if context.json {
        println!("{}", serde_json::to_string_pretty(&body)?);
        return Ok(());
    }
    let c = &body["commit"];
    println!("commit {}", c["sha"].as_str().unwrap_or(""));
    if let Some(parent) = c["parent_sha"].as_str() {
        println!("Parent: {parent}");
    }
    println!("Branch: {}", c["branch"].as_str().unwrap_or("main"));
    println!("Author: @{}", c["author_username"].as_str().unwrap_or(""));
    println!("Date:   {}", c["created_at"].as_str().unwrap_or(""));
    println!();
    for line in c["message"].as_str().unwrap_or("").lines() {
        println!("    {line}");
    }
    println!();
    print_diffs(&body["diffs"]);
    Ok(())
}

pub async fn blame_cmd(context: &Context, args: BlameArgs) -> Result<()> {
    let target = resolve_repo_ref(context, args.repo.as_deref()).await?;
    let mut endpoint = format!("{}/blame/{}", target.api_base(), encode_rel_path(&args.path));
    let ref_opt = args.git_ref.or_else(detect_local_branch);
    if let Some(r) = ref_opt.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        endpoint.push_str(&format!("?ref={}", encode_segment(r)));
    }
    let res = client::response(
        context
            .request_optional_auth_on_server(&target.server, Method::GET, &endpoint)
            .send()
            .await?,
    )
    .await?;
    let body: Value = res.json().await?;
    if context.json {
        println!("{}", serde_json::to_string_pretty(&body)?);
        return Ok(());
    }
    for line in body["lines"].as_array().into_iter().flatten() {
        let short = line["short_sha"].as_str().unwrap_or("");
        let author = line["author_username"].as_str().unwrap_or("");
        let num = line["line_number"].as_u64().unwrap_or(0);
        let content = line["content"].as_str().unwrap_or("");
        println!("{short} (@{author:<12} {num:>4}) {content}");
    }
    Ok(())
}

pub async fn branch_cmd(context: &Context, args: BranchArgs) -> Result<()> {
    let target = resolve_repo_ref(context, args.repo.as_deref()).await?;
    let api_base = target.api_base();
    match args.command.unwrap_or(BranchAction::List) {
        BranchAction::List => {
            let res = client::response(
                context
                    .request_optional_auth_on_server(
                        &target.server,
                        Method::GET,
                        &format!("{api_base}/branches"),
                    )
                    .send()
                    .await?,
            )
            .await?;
            let body: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&body)?);
                return Ok(());
            }
            let local_active = detect_local_branch();
            for b in body["branches"].as_array().into_iter().flatten() {
                let name = b["name"].as_str().unwrap_or("");
                let sha = b["head_sha"]
                    .as_str()
                    .map(|s| &s[..s.len().min(7)])
                    .unwrap_or("(empty)");
                let mark = if local_active.as_deref() == Some(name) { "*" } else { " " };
                let def = if b["is_default"].as_bool().unwrap_or(false) { " [default]" } else { "" };
                println!("{mark} {name:<20} {sha}{def}");
            }
            Ok(())
        }
        BranchAction::Create { name, from_ref } => {
            let source = from_ref.or_else(detect_local_branch);
            let res = client::response(
                context
                    .request_on_server(&target.server, Method::POST, &format!("{api_base}/branches"))?
                    .json(&json!({ "name": name, "from_ref": source }))
                    .send()
                    .await?,
            )
            .await?;
            let body: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&body)?);
            } else {
                println!("Created branch '{name}' on {}/{}.", target.owner, target.slug);
            }
            Ok(())
        }
        BranchAction::Delete { name } => {
            let _ = client::response(
                context
                    .request_on_server(
                        &target.server,
                        Method::DELETE,
                        &format!("{api_base}/branches/{}", encode_rel_path(&name)),
                    )?
                    .send()
                    .await?,
            )
            .await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&json!({ "deleted": name }))?);
            } else {
                println!("Deleted branch '{name}'.");
            }
            Ok(())
        }
    }
}

pub async fn checkout_cmd(context: &Context, args: CheckoutArgs) -> Result<()> {
    let abs = args
        .dir
        .canonicalize()
        .with_context(|| format!("Opening directory {}", args.dir.display()))?;
    let root = find_repo_root(&abs).context("Not inside a lapassion repository")?;
    let mut cfg = load_config(&root)?.unwrap_or_default();
    let prev_branch = cfg.active_branch().to_owned();

    if args.create {
        let target = resolve_repo_ref(context, None).await?;
        let _ = client::response(
            context
                .request_on_server(
                    &target.server,
                    Method::POST,
                    &format!("{}/branches", target.api_base()),
                )?
                .json(&json!({ "name": args.branch, "from_ref": prev_branch }))
                .send()
                .await?,
        )
        .await?;
    }

    cfg.branch = args.branch.clone();
    save_config(&root, &cfg)?;

    pull_repo(
        context,
        PullArgs {
            remote: None,
            branch: Some(args.branch.clone()),
            dir: root,
            force: args.force,
        },
    )
    .await?;

    if !context.json {
        println!("Switched to branch '{}'", args.branch);
    }
    Ok(())
}

pub async fn tag_cmd(context: &Context, args: TagArgs) -> Result<()> {
    let target = resolve_repo_ref(context, args.repo.as_deref()).await?;
    let api_base = target.api_base();
    match args.command.unwrap_or(TagAction::List) {
        TagAction::List => {
            let res = client::response(
                context
                    .request_optional_auth_on_server(
                        &target.server,
                        Method::GET,
                        &format!("{api_base}/tags"),
                    )
                    .send()
                    .await?,
            )
            .await?;
            let body: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&body)?);
                return Ok(());
            }
            let tags = body["tags"].as_array().map(Vec::as_slice).unwrap_or(&[]);
            if tags.is_empty() {
                println!("No tags yet.");
                return Ok(());
            }
            for t in tags {
                println!(
                    "{:<18} {}  {}",
                    t["name"].as_str().unwrap_or(""),
                    t["short_sha"].as_str().unwrap_or(""),
                    t["message"].as_str().unwrap_or("")
                );
            }
            Ok(())
        }
        TagAction::Create {
            name,
            target_ref,
            message,
        } => {
            let r = target_ref.or_else(detect_local_branch);
            let res = client::response(
                context
                    .request_on_server(&target.server, Method::POST, &format!("{api_base}/tags"))?
                    .json(&json!({ "name": name, "ref": r, "message": message }))
                    .send()
                    .await?,
            )
            .await?;
            let body: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&body)?);
            } else {
                println!("Created tag '{name}'.");
            }
            Ok(())
        }
        TagAction::Delete { name } => {
            let _ = client::response(
                context
                    .request_on_server(
                        &target.server,
                        Method::DELETE,
                        &format!("{api_base}/tags/{}", encode_rel_path(&name)),
                    )?
                    .send()
                    .await?,
            )
            .await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&json!({ "deleted": name }))?);
            } else {
                println!("Deleted tag '{name}'.");
            }
            Ok(())
        }
    }
}
