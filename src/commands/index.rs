use super::Context;
use crate::{archive, client};
use anyhow::Result;
use reqwest::Method;

pub(super) async fn run(context: &Context, reprepare: bool) -> Result<()> {
    let (root, id) = context.current_project()?;
    let (body, packing) = archive::body(root).await?;
    let path = if reprepare {
        format!("/api/projects/{id}/index?reprepare=true")
    } else {
        format!("/api/projects/{id}/index")
    };
    let response = context
        .request(Method::POST, &path)?
        .header("Content-Type", "application/gzip")
        .body(body)
        .send()
        .await;
    let packed = packing.await?;
    client::response(response?).await?;
    packed?;
    println!("{}/projects/{id}", client::web_url(&context.server));
    Ok(())
}
