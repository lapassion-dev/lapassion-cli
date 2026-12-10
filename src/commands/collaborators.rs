use super::Context;
use super::repo::{encode_segment, resolve_repo_ref};
use crate::args::{CollaboratorsAction, InvitationsAction};
use crate::client;
use anyhow::{Context as _, Result};
use reqwest::Method;
use serde_json::{Value, json};

pub(super) async fn run_collaborators(
    context: &Context,
    action: CollaboratorsAction,
) -> Result<()> {
    match action {
        CollaboratorsAction::List { repo } => {
            let target = resolve_repo_ref(context, repo.as_deref()).await?;
            let res = client::response(
                context
                    .request_on_server(
                        &target.server,
                        Method::GET,
                        &format!("{}/collaborators", target.api_base()),
                    )?
                    .send()
                    .await?,
            )
            .await?;
            let body: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&body)?);
                return Ok(());
            }
            println!(
                "Owner: @{} (owner)",
                body["owner"]["username"].as_str().unwrap_or("")
            );
            for c in body["collaborators"].as_array().into_iter().flatten() {
                println!(
                    "  @{}  [{}]  ({})  id={}",
                    c["username"].as_str().unwrap_or(""),
                    c["role"].as_str().unwrap_or(""),
                    c["status"].as_str().unwrap_or(""),
                    c["user_id"].as_str().unwrap_or("")
                );
            }
            Ok(())
        }
        CollaboratorsAction::Invite {
            username,
            repo,
            role,
        } => {
            let target = resolve_repo_ref(context, repo.as_deref()).await?;
            let res = client::response(
                context
                    .request_on_server(
                        &target.server,
                        Method::POST,
                        &format!("{}/collaborators", target.api_base()),
                    )?
                    .json(&json!({ "username": username, "role": role }))
                    .send()
                    .await?,
            )
            .await?;
            let row: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&row)?);
            } else {
                println!(
                    "Invited @{} as {} on {}/{}.",
                    row["username"].as_str().unwrap_or(&username),
                    row["role"].as_str().unwrap_or(&role),
                    target.owner,
                    target.slug
                );
            }
            Ok(())
        }
        CollaboratorsAction::Remove { user, repo } => {
            let target = resolve_repo_ref(context, repo.as_deref()).await?;
            let api_base = target.api_base();
            let user_id = if uuid::Uuid::parse_str(user.trim()).is_ok() {
                user.trim().to_owned()
            } else {
                let res = client::response(
                    context
                        .request_on_server(
                            &target.server,
                            Method::GET,
                            &format!("{api_base}/collaborators"),
                        )?
                        .send()
                        .await?,
                )
                .await?;
                let body: Value = res.json().await?;
                body["collaborators"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|c| {
                        c["username"]
                            .as_str()
                            .is_some_and(|u| u.eq_ignore_ascii_case(user.trim()))
                    })
                    .and_then(|c| c["user_id"].as_str())
                    .map(str::to_owned)
                    .with_context(|| format!("Collaborator '{user}' not found"))?
            };
            let _ = client::response(
                context
                    .request_on_server(
                        &target.server,
                        Method::DELETE,
                        &format!("{api_base}/collaborators/{}", encode_segment(&user_id)),
                    )?
                    .send()
                    .await?,
            )
            .await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&json!({ "removed": user_id }))?);
            } else {
                println!("Removed collaborator {user} from {}/{}.", target.owner, target.slug);
            }
            Ok(())
        }
    }
}

pub(super) async fn run_invitations(context: &Context, action: InvitationsAction) -> Result<()> {
    match action {
        InvitationsAction::List => {
            let res = client::response(
                context
                    .request(Method::GET, "/api/invitations")?
                    .send()
                    .await?,
            )
            .await?;
            let list: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&list)?);
                return Ok(());
            }
            let arr = list.as_array().map(Vec::as_slice).unwrap_or(&[]);
            if arr.is_empty() {
                println!("No pending invitations.");
                return Ok(());
            }
            for inv in arr {
                println!(
                    "{}  {}/{}  [{}]  invited by @{}",
                    inv["id"].as_str().unwrap_or(""),
                    inv["owner_username"].as_str().unwrap_or(""),
                    inv["repo_slug"].as_str().unwrap_or(""),
                    inv["role"].as_str().unwrap_or(""),
                    inv["invited_by_username"].as_str().unwrap_or("owner")
                );
            }
            Ok(())
        }
        InvitationsAction::Accept { id } => {
            let res = client::response(
                context
                    .request(
                        Method::POST,
                        &format!("/api/invitations/{}/accept", encode_segment(&id)),
                    )?
                    .send()
                    .await?,
            )
            .await?;
            let body: Value = res.json().await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&body)?);
            } else {
                println!("Accepted invitation {id}.");
            }
            Ok(())
        }
        InvitationsAction::Decline { id } => {
            let _ = client::response(
                context
                    .request(
                        Method::POST,
                        &format!("/api/invitations/{}/decline", encode_segment(&id)),
                    )?
                    .send()
                    .await?,
            )
            .await?;
            if context.json {
                println!("{}", serde_json::to_string_pretty(&json!({ "declined": id }))?);
            } else {
                println!("Declined invitation {id}.");
            }
            Ok(())
        }
    }
}
