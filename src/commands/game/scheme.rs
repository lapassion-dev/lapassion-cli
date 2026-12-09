use crate::args::GameSchemeAction;
use crate::client;
use crate::commands::Context;
use anyhow::{Result, bail};
use reqwest::Method;
use serde_json::{Value, json};
use std::path::Path;

pub(super) async fn run(context: &Context, action: GameSchemeAction) -> Result<()> {
    match action {
        GameSchemeAction::Schema => fetch_public(context, "/api/schema/game-scheme").await,
        GameSchemeAction::Example => fetch_public(context, "/api/schema/game-scheme/example").await,
        GameSchemeAction::Validate { file } => validate_scheme(context, &file).await,
        GameSchemeAction::Show { game, full } => show_scheme(context, &game, full).await,
        GameSchemeAction::Sync { game, file } => sync_scheme(context, &game, &file).await,
    }
}

async fn fetch_public(context: &Context, endpoint: &str) -> Result<()> {
    let res = client::response(
        context
            .http
            .get(format!("{}{endpoint}", context.server))
            .send()
            .await?,
    )
    .await?;
    let val: Value = res.json().await?;
    println!("{}", serde_json::to_string_pretty(&val)?);
    Ok(())
}

async fn validate_scheme(context: &Context, file: &Path) -> Result<()> {
    let payload = client::read_json_input(file)?;
    let res = client::response(
        context
            .http
            .post(format!("{}/api/schema/validate", context.server))
            .json(&json!({ "kind": "game_scheme", "payload": payload }))
            .send()
            .await?,
    )
    .await?;
    let report: Value = res.json().await?;
    let valid = report["valid"].as_bool().unwrap_or(false);

    if context.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else if valid {
        println!("VALID (game_scheme)");
        if let Some(warnings) = report["warnings"].as_array() {
            for w in warnings {
                println!(
                    "  warning [{}]: {}",
                    w["path"].as_str().unwrap_or("$"),
                    w["message"].as_str().unwrap_or("")
                );
            }
        }
    } else {
        eprintln!("INVALID (game_scheme):");
        if let Some(errors) = report["errors"].as_array() {
            for e in errors {
                eprintln!(
                    "  error   [{}]: {}",
                    e["path"].as_str().unwrap_or("$"),
                    e["message"].as_str().unwrap_or("")
                );
            }
        }
    }

    if !valid {
        bail!("Game scheme JSON validation failed");
    }
    Ok(())
}

async fn show_scheme(context: &Context, game: &str, full: bool) -> Result<()> {
    let res = client::response(
        context
            .request(Method::GET, &format!("/api/games/{game}/scheme"))?
            .send()
            .await?,
    )
    .await?;
    let body: Value = res.json().await?;
    if full {
        println!("{}", serde_json::to_string_pretty(&body)?);
    } else {
        println!("{}", serde_json::to_string_pretty(&body["game"]["scheme"])?);
    }
    Ok(())
}

async fn sync_scheme(context: &Context, game: &str, file: &Path) -> Result<()> {
    let payload = client::read_json_input(file)?;
    let res = client::response(
        context
            .request(Method::PUT, &format!("/api/games/{game}/scheme"))?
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
            "Synced scheme for '{}' ({}) — {} node(s), {} relation(s).",
            synced["game"]["name"].as_str().unwrap_or(""),
            synced["game"]["slug"].as_str().unwrap_or(""),
            synced["stats"]["node_count"],
            synced["stats"]["relation_count"],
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
    Ok(())
}
