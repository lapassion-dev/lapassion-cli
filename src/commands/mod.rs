mod auth;
mod index;
mod projects;

use crate::{
    args::{Action, Args},
    client, input,
};
use anyhow::Result;
use reqwest::Method;
use std::path::PathBuf;

pub(super) struct Context {
    pub config: client::Config,
    pub server: String,
    pub http: reqwest::Client,
    pub project: Option<uuid::Uuid>,
}

impl Context {
    pub fn request(&self, method: Method, path: &str) -> Result<reqwest::RequestBuilder> {
        client::request(&self.http, &self.config, &self.server, method, path)
    }

    pub fn current_project(&self) -> Result<(PathBuf, String)> {
        let root = input::project_root()?;
        let id = self.config.project(&self.server, &root, self.project)?;
        Ok((root, id))
    }
}

pub async fn run(args: Args) -> Result<()> {
    let config = client::Config::load()?;
    let server = client::server(args.server, &config)?;
    let mut context = Context {
        config,
        server,
        http: client::http()?,
        project: args.project,
    };
    match args.command {
        Action::Login(credentials) => auth::login(&mut context, credentials).await,
        Action::Project { command } => projects::run(&mut context, command).await,
        Action::Index { reprepare } => index::run(&context, reprepare).await,
    }
}
