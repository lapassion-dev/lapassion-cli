mod auth;
mod collaborators;
mod completions;
mod history;
mod manage;
mod repo;
mod scheme;
mod tasks;
mod uninstall;

use crate::{
    args::{Action, Args},
    client,
};
use anyhow::Result;
use reqwest::Method;

pub(super) struct Context {
    pub config: client::Config,
    pub server: String,
    pub api_key: Option<String>,
    pub http: reqwest::Client,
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

    pub fn request_on_server(
        &self,
        server: &str,
        method: Method,
        path: &str,
    ) -> Result<reqwest::RequestBuilder> {
        client::request(
            &self.http,
            &self.config,
            server,
            self.api_key.as_deref(),
            method,
            path,
        )
    }

    pub fn request_optional_auth_on_server(
        &self,
        server: &str,
        method: Method,
        path: &str,
    ) -> reqwest::RequestBuilder {
        client::request_optional_auth(
            &self.http,
            &self.config,
            server,
            self.api_key.as_deref(),
            method,
            path,
        )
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
        json: args.json,
    };
    match args.command {
        Action::Clone(clone_args) => repo::clone_repo(&context, clone_args).await,
        Action::Commit(commit_args) => repo::commit_repo(&context, commit_args).await,
        Action::Push(push_args) => repo::push_repo(&context, push_args).await,
        Action::Pull(pull_args) => repo::pull_repo(&context, pull_args).await,
        Action::Status(status_args) => repo::status_repo(&context, status_args).await,
        Action::Log(log_args) => history::log_cmd(&context, log_args).await,
        Action::Diff(diff_args) => history::diff_cmd(&context, diff_args).await,
        Action::Show(show_args) => history::show_cmd(&context, show_args).await,
        Action::Branch(branch_args) => history::branch_cmd(&context, branch_args).await,
        Action::Checkout(co_args) => history::checkout_cmd(&context, co_args).await,
        Action::Tag(tag_args) => history::tag_cmd(&context, tag_args).await,
        Action::Blame(blame_args) => history::blame_cmd(&context, blame_args).await,
        Action::Init(init_args) => repo::init_repo(&context, init_args),
        Action::Remote(remote_args) => repo::remote_cmd(&context, remote_args),
        Action::Scheme { command } => scheme::run(&context, command).await,
        Action::Tasks { command } => tasks::run(&context, command).await,
        Action::Repo { command } => manage::run(&context, command).await,
        Action::Collaborators { command } => collaborators::run_collaborators(&context, command).await,
        Action::Invitations { command } => collaborators::run_invitations(&context, command).await,
        Action::Auth(auth_args) => auth::auth_key(&mut context, auth_args).await,
        Action::Login(credentials) => auth::login(&mut context, credentials).await,
        Action::Whoami => auth::whoami(&context).await,
        Action::Logout => auth::logout(&mut context),
        Action::Uninstall(_) | Action::Completions(_) => unreachable!(),
    }
}
