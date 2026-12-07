use crate::client;
use crate::commands::Context;
use anyhow::{Context as _, Result};
use reqwest::Method;
use serde_json::json;
use std::io::Cursor;
use std::path::Path;
use zip::ZipArchive;

#[allow(clippy::too_many_arguments)]
pub(super) async fn run(
    context: &Context,
    game: &str,
    format: &str,
    sample_rate: i32,
    channels: &str,
    include_portraits: bool,
    out_dir: &Path,
) -> Result<()> {
    let path = format!(
        "/api/games/{game}/export.zip?format={format}&sample_rate={sample_rate}&channels={channels}&include_portraits={include_portraits}"
    );
    let res = client::response(context.request(Method::GET, &path)?.send().await?).await?;
    let bytes = res.bytes().await?;

    std::fs::create_dir_all(out_dir)
        .with_context(|| format!("Creating output directory {}", out_dir.display()))?;

    let mut archive = ZipArchive::new(Cursor::new(bytes)).context("Reading export ZIP archive")?;
    let mut extracted_files = Vec::new();

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let Some(rel_path) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        let target = out_dir.join(&rel_path);
        if entry.is_dir() {
            std::fs::create_dir_all(&target)?;
        } else {
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut out_file = std::fs::File::create(&target)?;
            std::io::copy(&mut entry, &mut out_file)?;
            extracted_files.push(rel_path.to_string_lossy().to_string());
        }
    }

    if context.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "out": out_dir,
                "format": format,
                "sample_rate": sample_rate,
                "channels": channels,
                "files_count": extracted_files.len(),
                "manifest": out_dir.join("voice-map.json"),
                "files": extracted_files,
            }))?
        );
    } else {
        println!(
            "Exported {} file(s) ({format}, {sample_rate} Hz, {channels}) to {}",
            extracted_files.len(),
            out_dir.display()
        );
        println!("Manifest: {}", out_dir.join("voice-map.json").display());
    }
    Ok(())
}
