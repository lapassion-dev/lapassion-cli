mod audio;
mod game;
mod sfx;

pub use audio::*;
pub use game::*;
pub use sfx::*;

use crate::help;
use clap::{Args as ClapArgs, Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "lapassion",
    version,
    about = "Unified CLI for La Passion Pool (code indexing/audits, game schemes, and embedded audio studio)",
    arg_required_else_help = true,
    after_help = "Run 'lapassion help' or 'lapassion --help' for the full guide.",
    after_long_help = help::GUIDE
)]
pub struct Args {
    /// Pool URL (overrides LAPASSION_POOL_URL / POOL_URL, saved server, and default)
    #[arg(long, global = true, value_name = "URL")]
    pub server: Option<String>,
    /// Personal API key from Settings (overrides LAPASSION_API_KEY and saved credentials)
    #[arg(long, global = true, value_name = "KEY")]
    pub api_key: Option<String>,
    /// Use an owned project UUID instead of the current folder's saved project
    #[arg(long, global = true, value_name = "UUID")]
    pub project: Option<uuid::Uuid>,
    /// Output machine-readable JSON (supported by auth, game, and audio commands)
    #[arg(long, global = true)]
    pub json: bool,
    #[command(subcommand)]
    pub command: Action,
}

#[derive(Subcommand)]
pub enum Action {
    /// Authenticate with a personal API key created in Settings (recommended for agents & CI)
    Auth(AuthArgs),
    /// Log into La Passion with username & password and save a private CLI session token
    #[command(
        long_about = "Log into an existing La Passion account. Passwords are prompted without echo. With --password-stdin, supply one password line."
    )]
    Login(Credentials),
    /// Show the currently saved server and verify active credentials (API key or session)
    #[command(visible_alias = "status")]
    Whoami,
    /// Remove saved API key and CLI session for the selected server
    Logout,
    /// Uninstall the lapassion CLI binary and saved configuration
    Uninstall(UninstallArgs),
    /// Generate or install shell tab completions (zsh, bash, fish, powershell, elvish)
    Completions(CompletionsArgs),
    /// Manage and index code refactor/audit projects (create, index, cancel)
    #[command(arg_required_else_help = true)]
    Project {
        #[command(subcommand)]
        command: ProjectAction,
    },
    /// Manage games, dynamic game schemes, and embedded Audio Studio
    #[command(arg_required_else_help = true)]
    Game {
        #[command(subcommand)]
        command: GameTopAction,
    },
    /// Alias for 'lapassion game audio' (Game Audio Studio voices, SFX, and exports)
    #[command(arg_required_else_help = true)]
    Audio {
        #[command(subcommand)]
        command: AudioAction,
    },
}

#[derive(ClapArgs)]
pub struct AuthArgs {
    /// API key created in Settings (prompted securely if omitted)
    #[arg(long, value_name = "KEY")]
    pub key: Option<String>,
    /// Read API key from stdin (one line)
    #[arg(long)]
    pub key_stdin: bool,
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

#[derive(ClapArgs)]
pub struct UninstallArgs {
    /// Skip confirmation prompt
    #[arg(long, short = 'y')]
    pub yes: bool,
    /// Keep saved configuration and credentials
    #[arg(long)]
    pub keep_config: bool,
}

#[derive(ClapArgs)]
pub struct CompletionsArgs {
    /// Target shell (zsh, bash, fish, powershell, elvish)
    #[arg(value_enum)]
    pub shell: clap_complete::Shell,
    /// Install completion script into your shell's user completion directory
    #[arg(long)]
    pub install: bool,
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
