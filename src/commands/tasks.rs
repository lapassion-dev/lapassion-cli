use super::Context;
use super::repo::{encode_segment, resolve_repo_ref};
use crate::args::TasksAction;
use crate::client;
use anyhow::{Context as _, Result, bail};
use reqwest::Method;
use serde_json::{Value, json};

async fn resolve_task_uuid(
    context: &Context,
    server: &str,
    api_base: &str,
    raw_id: &str,
) -> Result<String> {
    let needle = raw_id.trim();
    if uuid::Uuid::parse_str(needle).is_ok() {
        return Ok(needle.to_owned());
    }
    let res = client::response(
        context
            .request_optional_auth_on_server(server, Method::GET, &format!("{api_base}/tasks"))
            .send()
            .await?,
    )
    .await?;
    let body: Value = res.json().await?;
    let matches: Vec<&str> = body["tasks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| t["id"].as_str())
        .filter(|id| id.starts_with(needle))
        .collect();
    match matches.as_slice() {
        [only] => Ok((*only).to_owned()),
        [] => bail!("No task matching id prefix '{needle}'"),
        _ => bail!("Task id prefix '{needle}' is ambiguous; provide more characters"),
    }
}

pub(super) async fn run(context: &Context, action: TasksAction) -> Result<()> {
    match action {
        TasksAction::List { repo, status } => {
            let target = resolve_repo_ref(context, repo.as_deref()).await?;
            let mut path = format!("{}/tasks", target.api_base());
            if let Some(st) = status.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                path.push_str(&format!("?status={}", encode_segment(st)));
            }
            let res = client::response(
                context
                    .request_optional_auth_on_server(&target.server, Method::GET, &path)
                    .send()
                    .await?,
            )
            .await?;
            let body: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&body)?);
                return Ok(());
            }
            let tasks = body["tasks"]
                .as_array()
                .context("Invalid tasks response")?;
            if tasks.is_empty() {
                println!("No Kanban tasks for {}/{}.", target.owner, target.slug);
                return Ok(());
            }
            for t in tasks {
                let id = t["id"].as_str().unwrap_or("");
                let short_id: String = id.chars().take(8).collect();
                let st = t["status"].as_str().unwrap_or("todo");
                let kind = t["task_kind"].as_str().unwrap_or("general");
                let title = t["title"].as_str().unwrap_or("");
                let auto = if t["auto_generated"].as_bool().unwrap_or(false) {
                    " [auto]"
                } else {
                    ""
                };
                let node_tag = match (t["scheme_layer_id"].as_str(), t["scheme_node_id"].as_str()) {
                    (Some(l), Some(n)) if l != "root" => format!(" ({l}/{n})"),
                    (_, Some(n)) => format!(" ({n})"),
                    _ => String::new(),
                };
                println!("{short_id}  [{st:<11}]  {kind:<7}  {title}{auto}{node_tag}");
            }
            Ok(())
        }
        TasksAction::Create {
            title,
            repo,
            description,
            status,
            priority,
            kind,
        } => {
            let target = resolve_repo_ref(context, repo.as_deref()).await?;
            let res = client::response(
                context
                    .request_on_server(
                        &target.server,
                        Method::POST,
                        &format!("{}/tasks", target.api_base()),
                    )?
                    .json(&json!({
                        "title": title,
                        "description": description,
                        "status": status,
                        "priority": priority,
                        "task_kind": kind,
                    }))
                    .send()
                    .await?,
            )
            .await?;
            let task: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&task)?);
            } else {
                println!(
                    "Created task {} [{}] {}",
                    task["id"].as_str().unwrap_or(""),
                    task["status"].as_str().unwrap_or(""),
                    task["title"].as_str().unwrap_or("")
                );
            }
            Ok(())
        }
        TasksAction::Move {
            task_id,
            status,
            repo,
        } => {
            let target = resolve_repo_ref(context, repo.as_deref()).await?;
            let api_base = target.api_base();
            let full_id = resolve_task_uuid(context, &target.server, &api_base, &task_id).await?;
            let res = client::response(
                context
                    .request_on_server(
                        &target.server,
                        Method::PATCH,
                        &format!("{api_base}/tasks/{full_id}"),
                    )?
                    .json(&json!({ "status": status }))
                    .send()
                    .await?,
            )
            .await?;
            let task: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&task)?);
            } else {
                println!(
                    "Moved '{}' → {}",
                    task["title"].as_str().unwrap_or(&full_id),
                    task["status"].as_str().unwrap_or(&status)
                );
            }
            Ok(())
        }
        TasksAction::Delete { task_id, repo } => {
            let target = resolve_repo_ref(context, repo.as_deref()).await?;
            let api_base = target.api_base();
            let full_id = resolve_task_uuid(context, &target.server, &api_base, &task_id).await?;
            let _ = client::response(
                context
                    .request_on_server(
                        &target.server,
                        Method::DELETE,
                        &format!("{api_base}/tasks/{full_id}"),
                    )?
                    .send()
                    .await?,
            )
            .await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&json!({ "deleted": full_id }))?);
            } else {
                println!("Deleted task {full_id}.");
            }
            Ok(())
        }
    }
}
