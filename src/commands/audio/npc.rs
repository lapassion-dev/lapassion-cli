use crate::args::NpcAction;
use crate::client;
use crate::commands::Context;
use anyhow::{Context as _, Result};
use reqwest::Method;
use reqwest::multipart::{Form, Part};
use serde_json::{Value, json};

pub(super) async fn run(context: &Context, action: NpcAction) -> Result<()> {
    match action {
        NpcAction::List { game, chapter } => {
            let (_, chapter_id, _) = client::resolve_chapter_and_npc(
                &context.http,
                &context.config,
                &context.server,
                context.api_key.as_deref(),
                &game,
                &chapter,
                None,
            )
            .await?;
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
            let (_, _, npc_id) = client::resolve_chapter_and_npc(
                &context.http,
                &context.config,
                &context.server,
                context.api_key.as_deref(),
                &game,
                &chapter,
                Some(&npc),
            )
            .await?;
            let id = npc_id.context("NPC not found")?;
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
            let (_, chapter_id, _) = client::resolve_chapter_and_npc(
                &context.http,
                &context.config,
                &context.server,
                context.api_key.as_deref(),
                &game,
                &chapter,
                None,
            )
            .await?;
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
            let (_, _, npc_id) = client::resolve_chapter_and_npc(
                &context.http,
                &context.config,
                &context.server,
                context.api_key.as_deref(),
                &game,
                &chapter,
                Some(&npc),
            )
            .await?;
            let id = npc_id.context("NPC not found")?;
            let bytes = tokio::fs::read(&image)
                .await
                .with_context(|| format!("Reading image {}", image.display()))?;
            let filename = image
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("portrait.png")
                .to_owned();
            let form = Form::new()
                .text("propagate", if no_propagate { "false" } else { "true" })
                .part("file", Part::bytes(bytes).file_name(filename));
            let res = client::response(
                context
                    .request(Method::POST, &format!("/api/characters/{id}/portrait"))?
                    .multipart(form)
                    .send()
                    .await?,
            )
            .await?;
            let updated: Value = res.json().await?;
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
            let (_, _, npc_id) = client::resolve_chapter_and_npc(
                &context.http,
                &context.config,
                &context.server,
                context.api_key.as_deref(),
                &game,
                &chapter,
                Some(&npc),
            )
            .await?;
            let id = npc_id.context("NPC not found")?;
            let bytes = tokio::fs::read(&audio)
                .await
                .with_context(|| format!("Reading audio {}", audio.display()))?;
            let filename = audio
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("voice_ref.wav")
                .to_owned();
            let form = Form::new()
                .text("propagate", if no_propagate { "false" } else { "true" })
                .part("file", Part::bytes(bytes).file_name(filename));
            let res = client::response(
                context
                    .request(Method::POST, &format!("/api/characters/{id}/voice-ref"))?
                    .multipart(form)
                    .send()
                    .await?,
            )
            .await?;
            let updated: Value = res.json().await?;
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
            let (_, _, npc_id) = client::resolve_chapter_and_npc(
                &context.http,
                &context.config,
                &context.server,
                context.api_key.as_deref(),
                &game,
                &chapter,
                Some(&npc),
            )
            .await?;
            let id = npc_id.context("NPC not found")?;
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
            let (_, _, npc_id) = client::resolve_chapter_and_npc(
                &context.http,
                &context.config,
                &context.server,
                context.api_key.as_deref(),
                &game,
                &chapter,
                Some(&npc),
            )
            .await?;
            let id = npc_id.context("NPC not found")?;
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
            let (_, _, npc_id) = client::resolve_chapter_and_npc(
                &context.http,
                &context.config,
                &context.server,
                context.api_key.as_deref(),
                &game,
                &chapter,
                Some(&npc),
            )
            .await?;
            let id = npc_id.context("NPC not found")?;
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
            let (_, _, npc_id) = client::resolve_chapter_and_npc(
                &context.http,
                &context.config,
                &context.server,
                context.api_key.as_deref(),
                &game,
                &chapter,
                Some(&npc),
            )
            .await?;
            let id = npc_id.context("NPC not found")?;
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
