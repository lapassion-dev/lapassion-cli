use super::Context;
use crate::{
    args::{AuthArgs, Credentials},
    client, input,
};
use anyhow::{Context as _, Result, ensure};
use reqwest::Method;
use serde_json::{Value, json};
use std::io::BufRead;

pub(super) async fn auth_key(context: &mut Context, args: AuthArgs) -> Result<()> {
    let key = if let Some(k) = args.key.or_else(|| context.api_key.clone()) {
        k.trim().to_owned()
    } else if args.key_stdin {
        let mut line = String::new();
        std::io::stdin()
            .lock()
            .read_line(&mut line)
            .context("Reading API key from stdin")?;
        line.trim().to_owned()
    } else {
        rpassword::prompt_password("API key (from Settings): ")?
            .trim()
            .to_owned()
    };
    ensure!(!key.is_empty(), "API key cannot be empty");

    let res = client::response(
        context
            .http
            .get(format!("{}/api/auth/whoami", context.server))
            .bearer_auth(&key)
            .send()
            .await?,
    )
    .await?;
    let info: Value = res.json().await?;

    let user = client::User {
        id: info["user_id"].as_str().unwrap_or_default().to_owned(),
        username: info["username"].as_str().unwrap_or_default().to_owned(),
    };

    context.config.current_server = Some(context.server.clone());
    context
        .config
        .api_keys
        .insert(context.server.clone(), key);
    if !user.id.is_empty() {
        context
            .config
            .api_key_users
            .insert(context.server.clone(), user);
    }
    context.config.save()?;

    if context.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({ "server": context.server, "auth": info }))?
        );
    } else {
        println!(
            "Authenticated against {} as '{}' using key '{}' ({}).",
            context.server,
            info["username"].as_str().unwrap_or(""),
            info["name"].as_str().unwrap_or("api_key"),
            info["prefix"].as_str().unwrap_or("")
        );
    }
    Ok(())
}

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
    let logged_user = session.user.username.clone();
    context
        .config
        .sessions
        .insert(context.server.clone(), session);
    context.config.current_server = Some(context.server.clone());
    context.config.save()?;

    if context.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "server": context.server,
                "username": logged_user,
                "mode": "session"
            }))?
        );
    } else {
        println!(
            "Logged in as {} ({})\nNext: lapassion repo list  |  lapassion clone <url>",
            logged_user, context.server
        );
    }
    Ok(())
}

pub(super) async fn whoami(context: &Context) -> Result<()> {
    let res = client::response(
        context
            .request(Method::GET, "/api/auth/whoami")?
            .send()
            .await?,
    )
    .await?;
    let info: Value = res.json().await?;
    if context.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({ "server": context.server, "auth": info }))?
        );
    } else {
        println!("Server: {}", context.server);
        println!("User:   {}", info["username"].as_str().unwrap_or(""));
        println!("Mode:   {}", info["mode"].as_str().unwrap_or(""));
        if info["mode"].as_str() == Some("api_key") {
            println!(
                "Key:    {} ({})",
                info["name"].as_str().unwrap_or("api_key"),
                info["prefix"].as_str().unwrap_or("")
            );
        }
    }
    Ok(())
}

pub(super) fn logout(context: &mut Context) -> Result<()> {
    let removed_key = context.config.api_keys.remove(&context.server).is_some();
    context.config.api_key_users.remove(&context.server);
    let removed_session = context.config.sessions.remove(&context.server).is_some();
    let removed = removed_key || removed_session;
    if context.config.current_server.as_deref() == Some(context.server.as_str()) {
        context.config.current_server = context
            .config
            .api_keys
            .keys()
            .next()
            .or_else(|| context.config.sessions.keys().next())
            .cloned();
    }
    context.config.save()?;
    if context.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "server": context.server,
                "removed": removed
            }))?
        );
    } else if removed {
        println!("Removed saved credentials for {}.", context.server);
    } else {
        println!("No saved credentials found for {}.", context.server);
    }
    Ok(())
}
