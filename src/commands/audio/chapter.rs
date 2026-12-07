use crate::args::ChapterAction;
use crate::client;
use crate::commands::Context;
use anyhow::Result;
use reqwest::Method;
use serde_json::{Value, json};

pub(super) async fn run(context: &Context, action: ChapterAction) -> Result<()> {
    match action {
        ChapterAction::List { game } => {
            let res = client::response(
                context
                    .request(Method::GET, &format!("/api/games/{game}/chapters"))?
                    .send()
                    .await?,
            )
            .await?;
            let list: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&list)?);
            } else if let Some(arr) = list.as_array() {
                for ch in arr {
                    println!(
                        "{:<24} {:<32} order={} id={}",
                        ch["slug"].as_str().unwrap_or(""),
                        ch["title"].as_str().unwrap_or(""),
                        ch["sort_order"],
                        ch["id"].as_str().unwrap_or(""),
                    );
                }
            }
        }
        ChapterAction::Create {
            game,
            title,
            slug,
            description,
            order,
        } => {
            let res = client::response(
                context
                    .request(Method::POST, &format!("/api/games/{game}/chapters"))?
                    .json(&json!({
                        "title": title,
                        "slug": slug,
                        "description": description,
                        "sort_order": order,
                    }))
                    .send()
                    .await?,
            )
            .await?;
            let ch: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&ch)?);
            } else {
                println!(
                    "Created chapter '{}' (slug: {}, id: {})",
                    ch["title"].as_str().unwrap_or(""),
                    ch["slug"].as_str().unwrap_or(""),
                    ch["id"].as_str().unwrap_or(""),
                );
            }
        }
        ChapterAction::Delete { id } => {
            client::response(
                context
                    .request(Method::DELETE, &format!("/api/chapters/{id}"))?
                    .send()
                    .await?,
            )
            .await?;
            if context.json {
                println!("{}", json!({ "deleted": id }));
            } else {
                println!("Deleted chapter {id}.");
            }
        }
    }
    Ok(())
}
