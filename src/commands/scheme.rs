use super::Context;
use super::repo::{encode_segment, resolve_repo_ref};
use crate::args::SchemeAction;
use crate::client;
use anyhow::{Result, bail};
use reqwest::Method;
use serde_json::{Value, json};

pub(super) async fn run(context: &Context, action: SchemeAction) -> Result<()> {
    match action {
        SchemeAction::Schema => {
            let res = client::response(
                context
                    .http
                    .get(format!("{}/api/schema/scheme", context.server))
                    .send()
                    .await?,
            )
            .await?;
            let body: Value = res.json().await?;
            println!("{}", serde_json::to_string_pretty(&body)?);
            Ok(())
        }
        SchemeAction::Example => {
            let res = client::response(
                context
                    .http
                    .get(format!("{}/api/schema/scheme/example", context.server))
                    .send()
                    .await?,
            )
            .await?;
            let body: Value = res.json().await?;
            println!("{}", serde_json::to_string_pretty(&body)?);
            Ok(())
        }
        SchemeAction::Validate { file } => {
            let payload = client::read_json_input(&file)?;
            let res = client::response(
                context
                    .http
                    .post(format!("{}/api/schema/validate", context.server))
                    .json(&json!({ "payload": payload }))
                    .send()
                    .await?,
            )
            .await?;
            let report: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                let valid = report["valid"].as_bool().unwrap_or(false);
                println!("Valid: {valid}");
                for err in report["errors"].as_array().into_iter().flatten() {
                    println!(
                        "  error   [{}] {}",
                        err["path"].as_str().unwrap_or("$"),
                        err["message"].as_str().unwrap_or("")
                    );
                }
                for warn in report["warnings"].as_array().into_iter().flatten() {
                    println!(
                        "  warning [{}] {}",
                        warn["path"].as_str().unwrap_or("$"),
                        warn["message"].as_str().unwrap_or("")
                    );
                }
            }
            if !report["valid"].as_bool().unwrap_or(false) {
                bail!("Scheme validation failed");
            }
            Ok(())
        }
        SchemeAction::Show { repo } => {
            let target = resolve_repo_ref(context, repo.as_deref()).await?;
            let res = client::response(
                context
                    .request_optional_auth_on_server(
                        &target.server,
                        Method::GET,
                        &format!("{}/scheme", target.api_base()),
                    )
                    .send()
                    .await?,
            )
            .await?;
            let body: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&body)?);
            } else {
                println!("{}", serde_json::to_string_pretty(&body["repo"]["scheme"])?);
            }
            Ok(())
        }
        SchemeAction::Sync { file, repo } => {
            let target = resolve_repo_ref(context, repo.as_deref()).await?;
            let payload = client::read_json_input(&file)?;
            let res = client::response(
                context
                    .request_on_server(
                        &target.server,
                        Method::PUT,
                        &format!("{}/scheme", target.api_base()),
                    )?
                    .json(&payload)
                    .send()
                    .await?,
            )
            .await?;
            let body: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&body)?);
            } else {
                let stats = &body["stats"];
                let open_tasks = body["tasks"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter(|t| t["status"].as_str() != Some("done"))
                            .count()
                    })
                    .unwrap_or(0);
                println!(
                    "Synced scheme for {}/{} ({} nodes, {} arrows, {} layer(s); {} open Kanban task(s))",
                    target.owner,
                    target.slug,
                    stats["node_count"].as_i64().unwrap_or(0),
                    stats["relation_count"].as_i64().unwrap_or(0),
                    stats["layer_count"].as_i64().unwrap_or(1),
                    open_tasks
                );
                for warn in body["warnings"].as_array().into_iter().flatten() {
                    println!(
                        "  warning [{}] {}",
                        warn["path"].as_str().unwrap_or("$"),
                        warn["message"].as_str().unwrap_or("")
                    );
                }
            }
            Ok(())
        }
        SchemeAction::Image { repo, layer, out } => {
            let target = resolve_repo_ref(context, repo.as_deref()).await?;
            let mut path = format!("{}/scheme/image", target.api_base());
            if let Some(lid) = layer.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                path.push_str(&format!("?layer={}", encode_segment(lid)));
            }
            let res = client::response(
                context
                    .request_optional_auth_on_server(&target.server, Method::GET, &path)
                    .send()
                    .await?,
            )
            .await?;
            let svg = res.text().await?;
            if let Some(dest) = out {
                if let Some(parent) = dest.parent()
                    && !parent.as_os_str().is_empty()
                {
                    tokio::fs::create_dir_all(parent).await?;
                }
                tokio::fs::write(&dest, svg.as_bytes()).await?;
                if context.json {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&json!({
                            "repo": format!("{}/{}", target.owner, target.slug),
                            "layer": layer.unwrap_or_else(|| "root".into()),
                            "path": dest.display().to_string(),
                            "bytes": svg.len(),
                        }))?
                    );
                } else {
                    println!("Saved scheme image ({} bytes) to {}", svg.len(), dest.display());
                }
            } else {
                print!("{svg}");
            }
            Ok(())
        }
    }
}
