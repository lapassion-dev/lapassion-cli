use super::Context;
use super::repo::resolve_repo_ref;
use crate::args::RepoManageAction;
use crate::client;
use crate::input;
use anyhow::{Result, bail};
use reqwest::Method;
use serde_json::{Value, json};

pub(super) async fn run(context: &Context, action: RepoManageAction) -> Result<()> {
    match action {
        RepoManageAction::List => {
            let res = client::response(
                context
                    .request(Method::GET, "/api/repos")?
                    .send()
                    .await?,
            )
            .await?;
            let repos: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&repos)?);
                return Ok(());
            }
            let list = repos.as_array().map(Vec::as_slice).unwrap_or(&[]);
            if list.is_empty() {
                println!("No repositories yet. Create one with 'lapassion repo create <name>'.");
                return Ok(());
            }
            for r in list {
                let owner = r["owner_username"].as_str().unwrap_or("");
                let slug = r["slug"].as_str().unwrap_or("");
                let vis = r["visibility"].as_str().unwrap_or("private");
                let nodes = r["scheme_node_count"].as_i64().unwrap_or(0);
                let tasks = r["open_task_count"].as_i64().unwrap_or(0);
                let files = r["file_count"].as_i64().unwrap_or(0);
                println!(
                    "{owner}/{slug:<24}  [{vis:<7}]  {nodes} nodes  {tasks} todo  {files} files"
                );
            }
            Ok(())
        }
        RepoManageAction::Create {
            name,
            public,
            private: _,
            slug,
            description,
        } => {
            let visibility = if public { "public" } else { "private" };
            let mut body = json!({
                "name": name,
                "description": description,
                "visibility": visibility,
            });
            if let Some(s) = slug {
                body["slug"] = json!(s);
            }
            let res = client::response(
                context
                    .request(Method::POST, "/api/repos")?
                    .json(&body)
                    .send()
                    .await?,
            )
            .await?;
            let repo: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&repo)?);
            } else {
                let owner = repo["owner_username"].as_str().unwrap_or("");
                let slug = repo["slug"].as_str().unwrap_or("");
                let url = format!("{}/{owner}/{slug}", context.server);
                println!("Created {visibility} repository {owner}/{slug}");
                println!("  URL:   {url}");
                println!("  Clone: lapassion clone {url}");
            }
            Ok(())
        }
        RepoManageAction::Show { repo } => {
            let target = resolve_repo_ref(context, repo.as_deref()).await?;
            let res = client::response(
                context
                    .request_optional_auth_on_server(&target.server, Method::GET, &target.api_base())
                    .send()
                    .await?,
            )
            .await?;
            let info: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&info)?);
            } else {
                let r = &info["repo"];
                println!("Repository: {}/{}", target.owner, target.slug);
                println!("Visibility: {}", r["visibility"].as_str().unwrap_or(""));
                println!("URL:        {}", target.url());
                println!(
                    "Scheme:     {} nodes, {} arrows, {} layer(s)",
                    info["stats"]["node_count"].as_i64().unwrap_or(0),
                    info["stats"]["relation_count"].as_i64().unwrap_or(0),
                    info["stats"]["layer_count"].as_i64().unwrap_or(1)
                );
                println!(
                    "Kanban:     {} open / {} total tasks",
                    info["open_task_count"].as_u64().unwrap_or(0),
                    info["total_task_count"].as_u64().unwrap_or(0)
                );
                println!(
                    "Files:      {} file(s), {} bytes",
                    info["total_files"].as_u64().unwrap_or(0),
                    info["total_bytes"].as_i64().unwrap_or(0)
                );
            }
            Ok(())
        }
        RepoManageAction::Delete { repo, yes } => {
            let target = resolve_repo_ref(context, Some(&repo)).await?;
            if !yes {
                let answer = input::prompt(&format!(
                    "Delete repository {}/{}? Type 'yes' to confirm: ",
                    target.owner, target.slug
                ))?;
                if answer.trim() != "yes" {
                    bail!("Aborted.");
                }
            }
            let _ = client::response(
                context
                    .request_on_server(&target.server, Method::DELETE, &target.api_base())?
                    .send()
                    .await?,
            )
            .await?;
            if context.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "deleted": format!("{}/{}", target.owner, target.slug)
                    }))?
                );
            } else {
                println!("Deleted repository {}/{}.", target.owner, target.slug);
            }
            Ok(())
        }
    }
}
