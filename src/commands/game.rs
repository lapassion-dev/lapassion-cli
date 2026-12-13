use crate::args::GameAction;
use crate::client;
use crate::commands::Context;
use anyhow::Result;
use reqwest::Method;
use serde_json::{Value, json};

pub(super) async fn run(context: &Context, action: GameAction) -> Result<()> {
    match action {
        GameAction::List => {
            let res = client::response(context.request(Method::GET, "/api/games")?.send().await?)
                .await?;
            let games: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&games)?);
            } else if let Some(arr) = games.as_array() {
                if arr.is_empty() {
                    println!("No games yet.");
                } else {
                    for g in arr {
                        println!(
                            "{:<28} {:<30} chapters={} npcs={} voiced={} sfx={}/{}",
                            g["slug"].as_str().unwrap_or(""),
                            g["name"].as_str().unwrap_or(""),
                            g["chapter_count"],
                            g["character_count"],
                            g["voiced_lines"],
                            g["voiced_sounds"].as_i64().unwrap_or(0),
                            g["sound_count"].as_i64().unwrap_or(0),
                        );
                    }
                }
            }
        }
        GameAction::Create {
            name,
            slug,
            description,
            format,
        } => {
            let res = client::response(
                context
                    .request(Method::POST, "/api/games")?
                    .json(&json!({
                        "name": name,
                        "slug": slug,
                        "description": description,
                        "default_export_format": format,
                    }))
                    .send()
                    .await?,
            )
            .await?;
            let game: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&game)?);
            } else {
                println!(
                    "Created game '{}' (slug: {}, id: {})",
                    game["name"].as_str().unwrap_or(""),
                    game["slug"].as_str().unwrap_or(""),
                    game["id"].as_str().unwrap_or("")
                );
            }
        }
        GameAction::Show { game } => {
            let res = client::response(
                context
                    .request(Method::GET, &format!("/api/games/{game}"))?
                    .send()
                    .await?,
            )
            .await?;
            let ws: Value = res.json().await?;
            println!("{}", serde_json::to_string_pretty(&ws)?);
        }
        GameAction::Sync { file } => {
            let payload = client::read_json_input(&file)?;
            let res = client::response(
                context
                    .request(Method::POST, "/api/games/sync")?
                    .json(&payload)
                    .send()
                    .await?,
            )
            .await?;
            let synced: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&synced)?);
            } else {
                println!(
                    "Synced game '{}' ({}) — {} chapter(s), {} character(s), {} sound(s).",
                    synced["game"]["name"].as_str().unwrap_or(""),
                    synced["game"]["slug"].as_str().unwrap_or(""),
                    synced["chapters_synced"],
                    synced["characters_synced"],
                    synced["sounds_synced"],
                );
                if let Some(warnings) = synced["warnings"].as_array() {
                    for w in warnings {
                        eprintln!(
                            "  warning [{}]: {}",
                            w["path"].as_str().unwrap_or("$"),
                            w["message"].as_str().unwrap_or("")
                        );
                    }
                }
            }
        }
        GameAction::Generate {
            game,
            scope,
            chapter,
            only_missing,
            voice_engine,
            sfx_engine,
        } => {
            let chapter_id = if let Some(ch_ref) = chapter.as_deref() {
                let (_, cid, _) = client::resolve_chapter_and_npc(
                    &context.http,
                    &context.config,
                    &context.server,
                    context.api_key.as_deref(),
                    &game,
                    ch_ref,
                    None,
                )
                .await?;
                Some(cid)
            } else {
                None
            };
            let res = client::response(
                context
                    .request(Method::POST, &format!("/api/games/{game}/generate-all"))?
                    .json(&json!({
                        "scope": scope,
                        "chapter_id": chapter_id,
                        "only_missing": only_missing,
                        "voice_engine": voice_engine,
                        "sfx_engine": sfx_engine,
                    }))
                    .send()
                    .await?,
            )
            .await?;
            let batch: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&batch)?);
            } else {
                println!(
                    "Queued {} generation job(s) for '{}' (scope: {}, only_missing: {}).",
                    batch["queued"], game, scope, only_missing
                );
            }
        }
        GameAction::Cancel {
            game,
            scope,
            chapter,
        } => {
            let chapter_id = if let Some(ch_ref) = chapter.as_deref() {
                let (_, cid, _) = client::resolve_chapter_and_npc(
                    &context.http,
                    &context.config,
                    &context.server,
                    context.api_key.as_deref(),
                    &game,
                    ch_ref,
                    None,
                )
                .await?;
                Some(cid)
            } else {
                None
            };
            let res = client::response(
                context
                    .request(Method::POST, &format!("/api/games/{game}/cancel-jobs"))?
                    .json(&json!({
                        "scope": scope,
                        "chapter_id": chapter_id,
                    }))
                    .send()
                    .await?,
            )
            .await?;
            let out: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&out)?);
            } else {
                println!(
                    "Cancelled {} active/queued job(s) for '{}' (scope: {}).",
                    out["cancelled"], game, scope
                );
            }
        }
        GameAction::Delete { game } => {
            client::response(
                context
                    .request(Method::DELETE, &format!("/api/games/{game}"))?
                    .send()
                    .await?,
            )
            .await?;
            if context.json {
                println!("{}", json!({ "deleted": game }));
            } else {
                println!("Deleted game '{game}'.");
            }
        }
    }
    Ok(())
}
