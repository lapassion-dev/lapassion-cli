use crate::args::SfxAction;
use crate::client;
use crate::commands::Context;
use anyhow::{Context as _, Result};
use reqwest::Method;
use reqwest::multipart::{Form, Part};
use serde_json::{Value, json};

async fn fetch_workspace(context: &Context, game: &str) -> Result<Value> {
    let res = client::response(
        context
            .request(Method::GET, &format!("/api/games/{game}"))?
            .send()
            .await?,
    )
    .await?;
    Ok(res.json().await?)
}

fn find_chapter_id(ws: &Value, chapter_ref: &str) -> Result<String> {
    let chapters = ws["chapters"]
        .as_array()
        .context("Invalid workspace chapters")?;
    let ch = chapters
        .iter()
        .find(|c| {
            c["id"].as_str() == Some(chapter_ref)
                || c["slug"]
                    .as_str()
                    .is_some_and(|s| s.eq_ignore_ascii_case(chapter_ref))
        })
        .with_context(|| format!("Chapter '{chapter_ref}' not found"))?;
    Ok(ch["id"].as_str().context("Missing chapter id")?.to_owned())
}

fn find_sound_id(ws: &Value, chapter_id: Option<&str>, sound_ref: &str) -> Result<String> {
    let sounds = ws["sounds"]
        .as_array()
        .context("Invalid workspace sounds")?;
    let found = sounds
        .iter()
        .find(|s| {
            let scope_ok = match chapter_id {
                Some(cid) => s["chapter_id"].as_str() == Some(cid),
                None => s["chapter_id"].is_null(),
            };
            let key_ok = s["id"].as_str() == Some(sound_ref)
                || s["sound_key"]
                    .as_str()
                    .is_some_and(|k| k.eq_ignore_ascii_case(sound_ref));
            scope_ok && key_ok
        })
        .or_else(|| {
            sounds.iter().find(|s| {
                s["id"].as_str() == Some(sound_ref)
                    || s["sound_key"]
                        .as_str()
                        .is_some_and(|k| k.eq_ignore_ascii_case(sound_ref))
            })
        })
        .with_context(|| format!("Sound effect '{sound_ref}' not found"))?;
    Ok(found["id"].as_str().context("Missing sound id")?.to_owned())
}

pub(super) async fn run(context: &Context, action: SfxAction) -> Result<()> {
    match action {
        SfxAction::List { game, chapter } => {
            let ws = fetch_workspace(context, &game).await?;
            let filter_ch_id = match chapter.as_deref() {
                Some("global") => Some(None),
                Some(ch_ref) => Some(Some(find_chapter_id(&ws, ch_ref)?)),
                None => None,
            };
            let sounds: Vec<&Value> = ws["sounds"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter(|s| match &filter_ch_id {
                            None => true,
                            Some(None) => s["chapter_id"].is_null(),
                            Some(Some(cid)) => s["chapter_id"].as_str() == Some(cid.as_str()),
                        })
                        .collect()
                })
                .unwrap_or_default();

            if context.json {
                println!("{}", serde_json::to_string_pretty(&sounds)?);
            } else if sounds.is_empty() {
                println!("No sound effects found.");
            } else {
                for s in sounds {
                    let scope = if s["chapter_id"].is_null() {
                        "global"
                    } else {
                        "chapter"
                    };
                    println!(
                        "{:<24} {:<12} {:<8} {:>4.1}s {:>+5.1}dB  audio={:<5}  {}",
                        s["sound_key"].as_str().unwrap_or(""),
                        s["category"].as_str().unwrap_or(""),
                        scope,
                        s["duration_secs"].as_f64().unwrap_or(3.0),
                        s["volume_db"].as_f64().unwrap_or(0.0),
                        s["has_audio"].as_bool().unwrap_or(false),
                        s["name"].as_str().unwrap_or(""),
                    );
                }
            }
        }
        SfxAction::Upsert {
            game,
            chapter,
            key,
            name,
            category,
            prompt,
            negative_prompt,
            description,
            duration,
            volume_db,
            loopable,
            engine,
        } => {
            let chapter_id = if let Some(ch_ref) = chapter.as_deref() {
                let ws = fetch_workspace(context, &game).await?;
                Some(find_chapter_id(&ws, ch_ref)?)
            } else {
                None
            };
            let res = client::response(
                context
                    .request(Method::POST, &format!("/api/games/{game}/sounds"))?
                    .json(&json!({
                        "chapter_id": chapter_id,
                        "sound_key": key,
                        "name": name,
                        "category": category,
                        "description": description,
                        "prompt": prompt,
                        "negative_prompt": negative_prompt,
                        "duration_secs": duration,
                        "volume_db": volume_db,
                        "loopable": loopable,
                        "preferred_engine": engine,
                    }))
                    .send()
                    .await?,
            )
            .await?;
            let saved: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&saved)?);
            } else {
                println!(
                    "Upserted SFX '{}' (key: {}, id: {})",
                    saved["name"].as_str().unwrap_or(""),
                    saved["sound_key"].as_str().unwrap_or(""),
                    saved["id"].as_str().unwrap_or(""),
                );
            }
        }
        SfxAction::SetVolume {
            game,
            chapter,
            sound,
            volume_db,
        } => {
            let ws = fetch_workspace(context, &game).await?;
            let ch_id = chapter
                .as_deref()
                .map(|c| find_chapter_id(&ws, c))
                .transpose()?;
            let id = find_sound_id(&ws, ch_id.as_deref(), &sound)?;
            let res = client::response(
                context
                    .request(Method::PATCH, &format!("/api/sounds/{id}"))?
                    .json(&json!({ "volume_db": volume_db.clamp(-36.0, 12.0) }))
                    .send()
                    .await?,
            )
            .await?;
            let saved: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&saved)?);
            } else {
                println!(
                    "Set volume for '{}' to {:+.1} dB",
                    saved["sound_key"].as_str().unwrap_or(&sound),
                    saved["volume_db"].as_f64().unwrap_or(volume_db as f64),
                );
            }
        }
        SfxAction::UploadAudio {
            game,
            chapter,
            sound,
            audio,
        } => {
            let ws = fetch_workspace(context, &game).await?;
            let ch_id = chapter
                .as_deref()
                .map(|c| find_chapter_id(&ws, c))
                .transpose()?;
            let id = find_sound_id(&ws, ch_id.as_deref(), &sound)?;
            let bytes = tokio::fs::read(&audio)
                .await
                .with_context(|| format!("Reading audio {}", audio.display()))?;
            let filename = audio
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("sound.wav")
                .to_owned();
            let form = Form::new()
                .text("source_kind", "upload")
                .part("file", Part::bytes(bytes).file_name(filename));
            let res = client::response(
                context
                    .request(Method::POST, &format!("/api/sounds/{id}/upload"))?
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
                    "Uploaded active audio take {} for SFX '{sound}'.",
                    take["id"].as_str().unwrap_or("")
                );
            }
        }
        SfxAction::VideoRef {
            game,
            chapter,
            sound,
            url,
            start,
            duration,
            video,
        } => {
            let ws = fetch_workspace(context, &game).await?;
            let ch_id = chapter
                .as_deref()
                .map(|c| find_chapter_id(&ws, c))
                .transpose()?;
            let id = find_sound_id(&ws, ch_id.as_deref(), &sound)?;

            if let Some(video_url) = url {
                let res = client::response(
                    context
                        .request(Method::POST, &format!("/api/sounds/{id}/video-ref-url"))?
                        .json(&json!({
                            "url": video_url,
                            "start_secs": start,
                            "duration_secs": duration,
                        }))
                        .send()
                        .await?,
                )
                .await?;
                let updated: Value = res.json().await?;
                if context.json {
                    println!("{}", serde_json::to_string_pretty(&updated)?);
                } else {
                    println!(
                        "Fetched video reference from URL for SFX '{sound}' (MMAudio ready)."
                    );
                }
            } else if let Some(video_path) = video {
                let bytes = tokio::fs::read(&video_path)
                    .await
                    .with_context(|| format!("Reading video {}", video_path.display()))?;
                let filename = video_path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("clip.mp4")
                    .to_owned();
                let form = Form::new().part("file", Part::bytes(bytes).file_name(filename));
                let res = client::response(
                    context
                        .request(Method::POST, &format!("/api/sounds/{id}/video-ref"))?
                        .multipart(form)
                        .send()
                        .await?,
                )
                .await?;
                let updated: Value = res.json().await?;
                if context.json {
                    println!("{}", serde_json::to_string_pretty(&updated)?);
                } else {
                    println!("Uploaded video reference for SFX '{sound}' (MMAudio ready).");
                }
            } else {
                anyhow::bail!(
                    "Provide either a local <VIDEO> file path or --url <YOUTUBE_OR_VIDEO_URL>"
                );
            }
        }
        SfxAction::Generate {
            game,
            chapter,
            sound,
            prompt,
            duration,
            engine,
        } => {
            let ws = fetch_workspace(context, &game).await?;
            let ch_id = chapter
                .as_deref()
                .map(|c| find_chapter_id(&ws, c))
                .transpose()?;
            let id = find_sound_id(&ws, ch_id.as_deref(), &sound)?;
            let res = client::response(
                context
                    .request(Method::POST, &format!("/api/sounds/{id}/generate"))?
                    .json(&json!({
                        "prompt": prompt,
                        "duration_secs": duration,
                        "engine": engine,
                    }))
                    .send()
                    .await?,
            )
            .await?;
            let job: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&job)?);
            } else {
                println!(
                    "Queued SFX generation job {} for '{sound}' (engine: {}).",
                    job["id"].as_str().unwrap_or(""),
                    job["engine"].as_str().unwrap_or("auto")
                );
            }
        }
        SfxAction::Cancel {
            game,
            chapter,
            sound,
        } => {
            let ws = fetch_workspace(context, &game).await?;
            let ch_id = chapter
                .as_deref()
                .map(|c| find_chapter_id(&ws, c))
                .transpose()?;
            let id = find_sound_id(&ws, ch_id.as_deref(), &sound)?;
            let res = client::response(
                context
                    .request(Method::POST, &format!("/api/sounds/{id}/cancel-jobs"))?
                    .send()
                    .await?,
            )
            .await?;
            let out: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&out)?);
            } else {
                println!("Cancelled {} job(s) for SFX '{sound}'.", out["cancelled"]);
            }
        }
        SfxAction::Delete {
            game,
            chapter,
            sound,
        } => {
            let ws = fetch_workspace(context, &game).await?;
            let ch_id = chapter
                .as_deref()
                .map(|c| find_chapter_id(&ws, c))
                .transpose()?;
            let id = find_sound_id(&ws, ch_id.as_deref(), &sound)?;
            client::response(
                context
                    .request(Method::DELETE, &format!("/api/sounds/{id}"))?
                    .send()
                    .await?,
            )
            .await?;
            if context.json {
                println!("{}", json!({ "deleted": id }));
            } else {
                println!("Deleted SFX '{sound}' ({id}).");
            }
        }
    }
    Ok(())
}
