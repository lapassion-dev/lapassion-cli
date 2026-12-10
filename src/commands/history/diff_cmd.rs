use super::detect_local_branch;
use super::local_diff::build_local_file_diff;
use crate::args::DiffArgs;
use crate::client;
use crate::commands::Context;
use crate::commands::repo::{
    compute_local_diff, encode_rel_path, encode_segment, find_repo_root, load_config, load_index,
    resolve_repo_ref, scan_working_tree,
};
use anyhow::{Context as _, Result};
use reqwest::Method;
use serde_json::{Value, json};

pub fn print_diffs(diffs_val: &Value) {
    let Some(arr) = diffs_val.as_array() else {
        return;
    };
    if arr.is_empty() {
        println!("(no file changes)");
        return;
    }
    for d in arr {
        let path = d["path"].as_str().unwrap_or("");
        let status = d["status"].as_str().unwrap_or("modified");
        let add = d["additions"].as_i64().unwrap_or(0);
        let del = d["deletions"].as_i64().unwrap_or(0);
        println!("diff --lapassion a/{path} b/{path}  [{status}] (+{add}/-{del})");
        if d["is_binary"].as_bool().unwrap_or(false) {
            println!("Binary file differs\n");
            continue;
        }
        if d["truncated"].as_bool().unwrap_or(false) {
            println!("Large file diff omitted\n");
            continue;
        }
        for hunk in d["hunks"].as_array().into_iter().flatten() {
            println!("{}", hunk["header"].as_str().unwrap_or("@@"));
            for line in hunk["lines"].as_array().into_iter().flatten() {
                let prefix = match line["kind"].as_str().unwrap_or("context") {
                    "add" => "+",
                    "del" => "-",
                    _ => " ",
                };
                println!("{prefix}{}", line["content"].as_str().unwrap_or(""));
            }
        }
        println!();
    }
}

pub async fn diff_cmd(context: &Context, args: DiffArgs) -> Result<()> {
    // Mode 1: Remote ref comparison (1 or 2 args)
    if let Some(base) = args.base.as_deref() {
        let target = resolve_repo_ref(context, args.repo.as_deref()).await?;
        let head = args
            .head
            .clone()
            .or_else(detect_local_branch)
            .unwrap_or_else(|| "main".into());
        let endpoint = format!(
            "{}/compare?base={}&head={}",
            target.api_base(),
            encode_segment(base),
            encode_segment(&head)
        );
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
        } else {
            print_diffs(&body["diffs"]);
        }
        return Ok(());
    }

    // Mode 2: Local working-tree diff vs remote active branch
    let abs = args
        .dir
        .canonicalize()
        .with_context(|| format!("Opening directory {}", args.dir.display()))?;
    let root = find_repo_root(&abs).context("Not inside a lapassion repository")?;
    let cfg = load_config(&root)?.unwrap_or_default();
    let index = load_index(&root)?;
    let root_clone = root.clone();
    let local = tokio::task::spawn_blocking(move || scan_working_tree(&root_clone)).await??;
    let diff = compute_local_diff(&local, &index);
    if diff.is_clean() {
        if context.json {
            println!("{}", serde_json::to_string_pretty(&json!({ "diffs": [] }))?);
        } else {
            println!("No local changes.");
        }
        return Ok(());
    }

    let target = resolve_repo_ref(context, args.repo.as_deref()).await?;
    let branch = cfg.active_branch().to_owned();
    let mut diffs = Vec::new();

    for path in &diff.added {
        let new_bytes = tokio::fs::read(root.join(path)).await.unwrap_or_default();
        diffs.push(build_local_file_diff(path, "added", &[], &new_bytes));
    }

    for path in &diff.modified {
        let old_bytes = fetch_remote_raw(context, &target.server, &target.api_base(), path, &branch)
            .await
            .unwrap_or_default();
        let new_bytes = tokio::fs::read(root.join(path)).await.unwrap_or_default();
        diffs.push(build_local_file_diff(path, "modified", &old_bytes, &new_bytes));
    }

    for path in &diff.deleted {
        let old_bytes = fetch_remote_raw(context, &target.server, &target.api_base(), path, &branch)
            .await
            .unwrap_or_default();
        diffs.push(build_local_file_diff(path, "deleted", &old_bytes, &[]));
    }

    let diffs_val = Value::Array(diffs);
    if context.json {
        println!("{}", serde_json::to_string_pretty(&json!({ "diffs": diffs_val }))?);
    } else {
        print_diffs(&diffs_val);
    }
    Ok(())
}

async fn fetch_remote_raw(
    context: &Context,
    server: &str,
    api_base: &str,
    rel_path: &str,
    branch: &str,
) -> Result<Vec<u8>> {
    let endpoint = format!(
        "{api_base}/files/raw/{}?ref={}",
        encode_rel_path(rel_path),
        encode_segment(branch)
    );
    let res = client::response(
        context
            .request_optional_auth_on_server(server, Method::GET, &endpoint)
            .send()
            .await?,
    )
    .await?;
    Ok(res.bytes().await?.to_vec())
}
