mod scheme;

use super::{Context, audio};
use crate::args::{GameAction, GameTopAction};
use crate::client;
use anyhow::Result;
use reqwest::Method;
use serde_json::Value;

pub(super) async fn run(context: &Context, action: GameTopAction) -> Result<()> {
    match action {
        GameTopAction::List => audio::run_game_action(context, GameAction::List).await,
        GameTopAction::Create {
            name,
            slug,
            description,
            format,
        } => {
            audio::run_game_action(
                context,
                GameAction::Create {
                    name,
                    slug,
                    description,
                    format,
                },
            )
            .await
        }
        GameTopAction::Show { game } => show_game_overview(context, &game).await,
        GameTopAction::Delete { game } => {
            audio::run_game_action(context, GameAction::Delete { game }).await
        }
        GameTopAction::Scheme { command } => scheme::run(context, command).await,
        GameTopAction::Audio { command } => audio::run(context, command).await,
    }
}

async fn show_game_overview(context: &Context, game: &str) -> Result<()> {
    let res = client::response(
        context
            .request(Method::GET, &format!("/api/games/{game}/scheme"))?
            .send()
            .await?,
    )
    .await?;
    let body: Value = res.json().await?;
    if context.json {
        println!("{}", serde_json::to_string_pretty(&body)?);
    } else {
        let g = &body["game"];
        let st = &body["stats"];
        let au = &body["audio_summary"];
        println!(
            "{} (slug: {}, id: {})",
            g["name"].as_str().unwrap_or(""),
            g["slug"].as_str().unwrap_or(""),
            g["id"].as_str().unwrap_or("")
        );
        if let Some(desc) = g["description"].as_str().filter(|d| !d.is_empty()) {
            println!("  {desc}");
        }
        println!(
            "  Scheme: {} ({} nodes, {} relations)",
            if st["has_scheme"].as_bool().unwrap_or(false) {
                "configured"
            } else {
                "empty"
            },
            st["node_count"],
            st["relation_count"]
        );
        println!(
            "  Audio Studio: {} chapters, {} NPCs ({}/{} voiced), {} SFX",
            au["chapter_count"],
            au["character_count"],
            au["voiced_lines"],
            au["total_lines"],
            au["sound_count"]
        );
    }
    Ok(())
}
