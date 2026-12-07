use super::Context;
use crate::{args::Credentials, client, input};
use anyhow::Result;
use serde_json::json;

pub(super) async fn login(context: &mut Context, credentials: Credentials) -> Result<()> {
    let username = match credentials.username {
        Some(name) => name,
        None => input::prompt("Username: ")?,
    };
    let password = input::password(credentials.password_stdin, "Password: ")?;
    let body = json!({
        "username": username,
        "password": password,
        "client": "cli"
    });
    let response = client::response(
        context
            .http
            .post(format!("{}/api/auth/login", context.server))
            .json(&body)
            .send()
            .await?,
    )
    .await?;
    let session: client::Session = response.json().await?;
    println!(
        "Logged in as {} ({})\nNext: lapassion project create",
        session.user.username, context.server
    );
    context
        .config
        .sessions
        .insert(context.server.clone(), session);
    context.config.current_server = Some(context.server.clone());
    context.config.save()
}
