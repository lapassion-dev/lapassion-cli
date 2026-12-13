mod audio;
mod sfx;

pub use audio::*;
pub use sfx::*;

use crate::help;
use clap::{Args as ClapArgs, Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "lapassion",
    version,
    about = "CLI for La Passion Audio Studio — game voices, NPC scripts, SFX, and audio exports",
    arg_required_else_help = true,
    after_help = "Run 'lapassion --help' for the full Game Audio Studio guide.",
    after_long_help = help::GUIDE
)]
pub struct Args {
    /// Studio URL (overrides LAPASSION_POOL_URL / POOL_URL, saved server, and default)
    #[arg(long, global = true, value_name = "URL")]
    pub server: Option<String>,
    /// Personal API key from Settings (overrides LAPASSION_API_KEY and saved credentials)
    #[arg(long, global = true, value_name = "KEY")]
    pub api_key: Option<String>,
    /// Output machine-readable JSON
    #[arg(long, global = true)]
    pub json: bool,
    #[command(subcommand)]
    pub command: Action,
}

#[derive(Subcommand)]
pub enum Action {
    /// Authenticate with a personal API key created in Settings (recommended for agents & CI)
    Auth(AuthArgs),
    /// Log into La Passion Audio Studio with username & password
    Login(Credentials),
    /// Show the saved server and verify active credentials (API key or session)
    #[command(visible_alias = "status")]
    Whoami,
    /// Remove saved API key and CLI session for the selected server
    Logout,
    /// Inspect JSON schema and canonical example for LLM agents
    #[command(arg_required_else_help = true)]
    Schema {
        #[command(subcommand)]
        command: SchemaAction,
    },
    /// Validate a game or character JSON file against the server validator
    Validate {
        /// Path to JSON file (or '-' for stdin)
        file: PathBuf,
        /// Payload kind: 'game' or 'character'
        #[arg(long, default_value = "game")]
        kind: String,
    },
    /// Manage games (list, create, show, sync, generate, cancel, delete)
    #[command(arg_required_else_help = true)]
    Game {
        #[command(subcommand)]
        command: GameAction,
    },
    /// Manage chapters inside a game
    #[command(arg_required_else_help = true)]
    Chapter {
        #[command(subcommand)]
        command: ChapterAction,
    },
    /// Manage NPCs, portraits, voice references, audio takes, and AI voice generation
    #[command(arg_required_else_help = true)]
    Npc {
        #[command(subcommand)]
        command: NpcAction,
    },
    /// Manage global and chapter sound effects (SFX) via Stable Audio 3 / MMAudio
    #[command(arg_required_else_help = true)]
    Sfx {
        #[command(subcommand)]
        command: SfxAction,
    },
    /// Export complete voice-map.json and transcoded audio files to a local directory
    Export {
        /// Game slug or UUID
        #[arg(long)]
        game: String,
        /// Target audio format: wav, ogg, mp3, flac
        #[arg(long, default_value = "ogg")]
        format: String,
        /// Sample rate in Hz
        #[arg(long, default_value_t = 44100)]
        sample_rate: i32,
        /// Channels: mono or stereo
        #[arg(long, default_value = "mono")]
        channels: String,
        /// Omit NPC portrait files from the export
        #[arg(long)]
        no_portraits: bool,
        /// Destination output directory
        #[arg(long, short = 'o')]
        out: PathBuf,
    },
    /// Generate or install shell tab completions (zsh, bash, fish, powershell, elvish)
    Completions(CompletionsArgs),
    /// Uninstall the lapassion CLI binary and saved configuration
    Uninstall(UninstallArgs),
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
