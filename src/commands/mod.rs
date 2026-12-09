mod audio;
mod auth;
mod completions;
mod game;
mod index;
mod projects;
mod uninstall;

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
    pub api_key: Option<String>,
    pub http: reqwest::Client,
    pub project: Option<uuid::Uuid>,
    pub json: bool,
}

impl Context {
    pub fn request(&self, method: Method, path: &str) -> Result<reqwest::RequestBuilder> {
        client::request(
            &self.http,
            &self.config,
            &self.server,
            self.api_key.as_deref(),
            method,
            path,
        )
    }

    pub fn current_project(&self) -> Result<(PathBuf, String)> {
        let root = input::project_root()?;
        let id = self.config.project(&self.server, &root, self.project)?;
        Ok((root, id))
    }
}

pub async fn run(args: Args) -> Result<()> {
    match args.command {
        Action::Uninstall(uninstall_args) => return uninstall::run(uninstall_args, args.json),
        Action::Completions(comp_args) => return completions::run(comp_args),
        _ => {}
    }
    let config = client::Config::load()?;
    let server = client::server(args.server, &config)?;
    let mut context = Context {
        config,
        server,
        api_key: args.api_key,
        http: client::http()?,
        project: args.project,
        json: args.json,
    };
    match args.command {
        Action::Auth(auth_args) => auth::auth_key(&mut context, auth_args).await,
        Action::Login(credentials) => auth::login(&mut context, credentials).await,
        Action::Whoami => auth::whoami(&context).await,
        Action::Logout => auth::logout(&mut context),
        Action::Uninstall(_) | Action::Completions(_) => unreachable!(),
        Action::Project { command } => projects::run(&mut context, command).await,
        Action::Game { command } => game::run(&context, command).await,
        Action::Audio { command } => audio::run(&context, command).await,
    }
}
