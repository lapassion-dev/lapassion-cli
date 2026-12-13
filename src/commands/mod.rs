mod auth;
mod chapter;
mod completions;
mod export;
mod game;
mod npc;
mod schema;
mod sfx;
mod uninstall;

use crate::{
    args::{Action, Args},
    client::{self, Config},
};
use anyhow::Result;
use reqwest::Method;

pub(crate) struct Context {
    pub(crate) server: String,
    pub(crate) api_key: Option<String>,
    pub(crate) json: bool,
    pub(crate) config: Config,
    pub(crate) http: reqwest::Client,
}

impl Context {
    pub(crate) fn request(&self, method: Method, path: &str) -> Result<reqwest::RequestBuilder> {
        client::request(
            &self.http,
            &self.config,
            &self.server,
            self.api_key.as_deref(),
            method,
            path,
        )
    }
}

pub async fn run(args: Args) -> Result<()> {
    match args.command {
        Action::Completions(c) => return completions::run(c),
        Action::Uninstall(u) => return uninstall::run(u, args.json),
        _ => {}
    }

    let config = Config::load()?;
    let server = client::server(args.server, &config)?;
    let http = client::http()?;
    let mut context = Context {
        server,
        api_key: args.api_key,
        json: args.json,
        config,
        http,
    };

    match args.command {
        Action::Auth(a) => auth::auth_key(&mut context, a).await,
        Action::Login(c) => auth::login(&mut context, c).await,
        Action::Whoami => auth::whoami(&context).await,
        Action::Logout => auth::logout(&mut context),
        Action::Schema { command } => schema::run_schema(&context, command).await,
        Action::Validate { file, kind } => schema::validate(&context, &file, &kind).await,
        Action::Game { command } => game::run(&context, command).await,
        Action::Chapter { command } => chapter::run(&context, command).await,
        Action::Npc { command } => npc::run(&context, command).await,
        Action::Sfx { command } => sfx::run(&context, command).await,
        Action::Export {
            game,
            format,
            sample_rate,
            channels,
            no_portraits,
            out,
        } => {
            export::run(
                &context,
                &game,
                &format,
                sample_rate,
                &channels,
                !no_portraits,
                &out,
            )
            .await
        }
        Action::Completions(_) | Action::Uninstall(_) => unreachable!(),
    }
}
