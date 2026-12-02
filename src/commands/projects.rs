use super::Context;
use crate::{args::ProjectAction, client, input};
use anyhow::Result;
use reqwest::Method;
use serde_json::json;

pub(super) async fn run(context: &mut Context, command: ProjectAction) -> Result<()> {
    match command {
        ProjectAction::Create { name } => create(context, name).await,
        ProjectAction::Delete => delete(context).await,
        ProjectAction::Cancel => cancel(context).await,
    }
}

async fn create(context: &mut Context, name: Option<String>) -> Result<()> {
    let root = input::project_root()?;
    let name = name.unwrap_or_else(|| {
        root.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    });
    let project: client::Project = client::response(
        context
            .request(Method::POST, "/api/projects")?
            .json(&json!({"name": name, "path": root}))
            .send()
            .await?,
    )
    .await?
    .json()
    .await?;
    let key = context.config.project_key(&context.server, &root)?;
    context.config.projects.insert(key, project.id.clone());
    context.config.save()?;
    println!(
        "Created {} ({})\nNext: lapassion index",
        project.name, project.id
    );
    Ok(())
}

async fn delete(context: &mut Context) -> Result<()> {
    let (root, id) = context.current_project()?;
    client::response(
        context
            .request(Method::DELETE, &format!("/api/projects/{id}"))?
            .send()
            .await?,
    )
    .await?;
    if context.project.is_none()
        && let Ok(key) = context.config.project_key(&context.server, &root)
    {
        context.config.projects.remove(&key);
        let _ = context.config.save();
    }
    println!("Deleted project {id}");
    Ok(())
}

async fn cancel(context: &Context) -> Result<()> {
    let (_, id) = context.current_project()?;
    client::response(
        context
            .request(Method::POST, &format!("/api/projects/{id}/cancel"))?
            .send()
            .await?,
    )
    .await?;
    println!("Cancellation requested");
    Ok(())
}
