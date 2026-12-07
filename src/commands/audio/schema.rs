use crate::args::SchemaAction;
use crate::client;
use crate::commands::Context;
use anyhow::{Result, bail};
use serde_json::{Value, json};
use std::path::Path;

pub(super) async fn run_schema(context: &Context, action: SchemaAction) -> Result<()> {
    let endpoint = match action {
        SchemaAction::Show => "/api/schema",
        SchemaAction::Example => "/api/schema/example",
    };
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

pub(super) async fn validate(context: &Context, file: &Path, kind: &str) -> Result<()> {
    let payload = client::read_json_input(file)?;
    let res = client::response(
        context
            .http
            .post(format!("{}/api/schema/validate", context.server))
            .json(&json!({ "kind": kind, "payload": payload }))
            .send()
            .await?,
    )
    .await?;
    let report: Value = res.json().await?;
    let valid = report["valid"].as_bool().unwrap_or(false);

    if context.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else if valid {
        println!("VALID ({kind})");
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
        eprintln!("INVALID ({kind}):");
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
        bail!("JSON validation failed");
    }
    Ok(())
}
