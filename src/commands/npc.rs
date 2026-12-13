use crate::args::NpcAction;
use crate::client;
use crate::commands::Context;
use anyhow::{Context as _, Result};
use reqwest::Method;
use reqwest::multipart::{Form, Part};
use serde_json::{Value, json};
use std::path::Path;

async fn resolve_chapter(context: &Context, game: &str, chapter: &str) -> Result<String> {
    let (_, chapter_id, _) = client::resolve_chapter_and_npc(
        &context.http,
        &context.config,
        &context.server,
        context.api_key.as_deref(),
        game,
        chapter,
        None,
    )
    .await?;
    Ok(chapter_id)
}

async fn resolve_npc(context: &Context, game: &str, chapter: &str, npc: &str) -> Result<String> {
    let (_, _, npc_id) = client::resolve_chapter_and_npc(
        &context.http,
        &context.config,
        &context.server,
        context.api_key.as_deref(),
        game,
        chapter,
        Some(npc),
    )
    .await?;
    npc_id.context("NPC not found")
}

async fn upload_npc_asset(
    context: &Context,
    endpoint: &str,
    path: &Path,
    fallback_name: &str,
    no_propagate: bool,
) -> Result<Value> {
    let bytes = tokio::fs::read(path)
        .await
        .with_context(|| format!("Reading {}", path.display()))?;
    let filename = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(fallback_name)
        .to_owned();
    let form = Form::new()
        .text("propagate", if no_propagate { "false" } else { "true" })
        .part("file", Part::bytes(bytes).file_name(filename));
    let res = client::response(
        context
            .request(Method::POST, endpoint)?
            .multipart(form)
            .send()
            .await?,
    )
    .await?;
    Ok(res.json().await?)
}

pub(super) async fn run(context: &Context, action: NpcAction) -> Result<()> {
    match action {
        NpcAction::List { game, chapter } => {
            let chapter_id = resolve_chapter(context, &game, &chapter).await?;
            let res = client::response(
                context
                    .request(
                        Method::GET,
                        &format!("/api/chapters/{chapter_id}/characters"),
                    )?
                    .send()
                    .await?,
            )
            .await?;
            let list: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&list)?);
            } else if let Some(arr) = list.as_array() {
                for c in arr {
                    println!(
                        "{:<24} {:<24} {:<18} id={}",
                        c["character_key"].as_str().unwrap_or(""),
                        c["name"].as_str().unwrap_or(""),
                        c["role"].as_str().unwrap_or(""),
                        c["id"].as_str().unwrap_or(""),
                    );
                }
            }
        }
        NpcAction::Show { game, chapter, npc } => {
            let id = resolve_npc(context, &game, &chapter, &npc).await?;
            let res = client::response(
                context
                    .request(Method::GET, &format!("/api/characters/{id}"))?
                    .send()
                    .await?,
            )
            .await?;
            let ch: Value = res.json().await?;
            println!("{}", serde_json::to_string_pretty(&ch)?);
        }
        NpcAction::Upsert {
            game,
            chapter,
            file,
        } => {
            let chapter_id = resolve_chapter(context, &game, &chapter).await?;
            let payload = client::read_json_input(&file)?;
            let res = client::response(
                context
                    .request(
                        Method::POST,
                        &format!("/api/chapters/{chapter_id}/characters"),
                    )?
                    .json(&payload)
                    .send()
                    .await?,
            )
            .await?;
            let saved: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&saved)?);
            } else {
                println!(
                    "Upserted NPC '{}' (key: {}, id: {})",
                    saved["name"].as_str().unwrap_or(""),
                    saved["character_key"].as_str().unwrap_or(""),
                    saved["id"].as_str().unwrap_or(""),
                );
            }
        }
        NpcAction::Portrait {
            game,
            chapter,
            npc,
            image,
            no_propagate,
        } => {
            let id = resolve_npc(context, &game, &chapter, &npc).await?;
            let updated = upload_npc_asset(
                context,
                &format!("/api/characters/{id}/portrait"),
                &image,
                "portrait.png",
                no_propagate,
            )
            .await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&updated)?);
            } else {
                println!("Uploaded portrait for NPC '{npc}'.");
            }
        }
        NpcAction::VoiceRef {
            game,
            chapter,
            npc,
            audio,
            no_propagate,
        } => {
            let id = resolve_npc(context, &game, &chapter, &npc).await?;
            let updated = upload_npc_asset(
                context,
                &format!("/api/characters/{id}/voice-ref"),
                &audio,
                "voice_ref.wav",
                no_propagate,
            )
            .await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&updated)?);
            } else {
                println!("Uploaded speaker voice reference for NPC '{npc}'.");
            }
        }
        NpcAction::UploadAudio {
            game,
            chapter,
            npc,
            line,
            group,
            audio,
        } => {
            let id = resolve_npc(context, &game, &chapter, &npc).await?;
            let bytes = tokio::fs::read(&audio)
                .await
                .with_context(|| format!("Reading audio {}", audio.display()))?;
            let filename = audio
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("line.wav")
                .to_owned();
            let form = Form::new()
                .text("group_id", group)
                .text("source_kind", "upload")
                .part("file", Part::bytes(bytes).file_name(filename));
            let res = client::response(
                context
                    .request(
                        Method::POST,
                        &format!("/api/characters/{id}/lines/{line}/upload"),
                    )?
                    .multipart(form)
                    .send()
                    .await?,
            )
            .await?;
            let take: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&take)?);
            } else {
                println!(
                    "Uploaded active audio take {} for {npc}:{line}.",
                    take["id"].as_str().unwrap_or("")
                );
            }
        }
        NpcAction::Generate {
            game,
            chapter,
            npc,
            line,
            only_missing,
            engine,
        } => {
            let id = resolve_npc(context, &game, &chapter, &npc).await?;
            if let Some(line_id) = line {
                let res = client::response(
                    context
                        .request(
                            Method::POST,
                            &format!("/api/characters/{id}/lines/{line_id}/generate"),
                        )?
                        .json(&json!({ "engine": engine }))
                        .send()
                        .await?,
                )
                .await?;
                let job: Value = res.json().await?;
                if context.json {
                    println!("{}", serde_json::to_string_pretty(&job)?);
                } else {
                    println!(
                        "Queued voice generation job {} for {npc}:{line_id}.",
                        job["id"].as_str().unwrap_or("")
                    );
                }
            } else {
                let res = client::response(
                    context
                        .request(Method::POST, &format!("/api/characters/{id}/generate-all"))?
                        .json(&json!({
                            "only_missing": only_missing,
                            "engine": engine,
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
                        "Queued {} voice generation job(s) for '{npc}'.",
                        batch["queued"]
                    );
                }
            }
        }
        NpcAction::Cancel { game, chapter, npc } => {
            let id = resolve_npc(context, &game, &chapter, &npc).await?;
            let res = client::response(
                context
                    .request(Method::POST, &format!("/api/characters/{id}/cancel-jobs"))?
                    .send()
                    .await?,
            )
            .await?;
            let out: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&out)?);
            } else {
                println!("Cancelled {} job(s) for NPC '{npc}'.", out["cancelled"]);
            }
        }
        NpcAction::Delete { game, chapter, npc } => {
            let id = resolve_npc(context, &game, &chapter, &npc).await?;
            client::response(
                context
                    .request(Method::DELETE, &format!("/api/characters/{id}"))?
                    .send()
                    .await?,
            )
            .await?;
            if context.json {
                println!("{}", json!({ "deleted": id }));
            } else {
                println!("Deleted NPC '{npc}' ({id}).");
            }
        }
    }
    Ok(())
}
