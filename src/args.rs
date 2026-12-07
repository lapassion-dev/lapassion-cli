use crate::help;
use clap::{Args as ClapArgs, Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "lapassion",
    version,
    about = "Upload local projects to La Passion for automated indexing and audit reports",
    arg_required_else_help = true,
    after_help = "Run 'lapassion help' or 'lapassion --help' for the full guide.",
    after_long_help = help::GUIDE
)]
pub struct Args {
    /// Pool URL; otherwise uses LAPASSION_POOL_URL / POOL_URL (.env), saved login server, or https://lapassion.dev
    #[arg(long, global = true, value_name = "URL")]
    pub server: Option<String>,
    /// Use an owned project UUID instead of the current folder's saved project
    #[arg(long, global = true, value_name = "UUID")]
    pub project: Option<uuid::Uuid>,
    #[command(subcommand)]
    pub command: Action,
}

#[derive(Subcommand)]
pub enum Action {
    /// Log into La Passion and save a private CLI session token
    #[command(
        long_about = "Log into an existing La Passion account. Passwords are prompted without echo. With --password-stdin, supply one password line."
    )]
    Login(Credentials),
    /// Manage and index projects (create, index, cancel)
    #[command(arg_required_else_help = true)]
    Project {
        #[command(subcommand)]
        command: ProjectAction,
    },
}

#[derive(ClapArgs)]
pub struct Credentials {
    /// Account username; prompted when omitted
    #[arg(long, value_name = "NAME")]
    pub username: Option<String>,
    /// Read password from stdin (one line)
    #[arg(long)]
    pub password_stdin: bool,
}

#[derive(Subcommand)]
pub enum ProjectAction {
    /// Create a new project record and bind it to the current folder
    Create {
        /// Project name; defaults to the current folder's name
        name: Option<String>,
    },
    /// Upload this folder and queue it for indexing
    #[command(
        long_about = "Upload the current folder (excluding .git and ignored paths) to the pool and queue it for indexing."
    )]
    Index,
    /// Cancel an active or queued indexing run for the selected project
    Cancel,
}
