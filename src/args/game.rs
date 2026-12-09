use super::AudioAction;
use clap::Subcommand;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum GameTopAction {
    /// List all games (scheme stats + embedded Audio Studio stats)
    List,
    /// Create a new game (embeds an Audio Studio automatically)
    Create {
        /// Display name of the game
        name: String,
        /// Optional lowercase slug (auto-derived from name if omitted)
        #[arg(long)]
        slug: Option<String>,
        /// Optional short description of the game
        #[arg(long, default_value = "")]
        description: String,
        /// Default audio export format (wav, ogg, mp3, flac)
        #[arg(long, default_value = "ogg")]
        format: String,
    },
    /// Show game details, dynamic scheme, and embedded Audio Studio summary
    Show {
        /// Game slug or UUID
        game: String,
    },
    /// Delete a game and all its scheme & Audio Studio data
    Delete {
        /// Game slug or UUID
        game: String,
    },
    /// Inspect, validate, and sync a game's dynamic design scheme JSON
    #[command(arg_required_else_help = true)]
    Scheme {
        #[command(subcommand)]
        command: GameSchemeAction,
    },
    /// Manage a game's embedded Audio Studio (chapters, NPCs, voices, SFX, export)
    #[command(arg_required_else_help = true)]
    Audio {
        #[command(subcommand)]
        command: AudioAction,
    },
}

#[derive(Subcommand)]
pub enum GameSchemeAction {
    /// Print the dynamic Game Scheme JSON schema & instructions for agents
    Schema,
    /// Print a complete example Game Scheme JSON (characters, mechanics, objects, params, relations)
    Example,
    /// Validate a Game Scheme JSON file (or '-' for stdin) against the server validator
    Validate {
        /// Path to scheme JSON file (or '-' for stdin)
        file: PathBuf,
    },
    /// Show the current scheme JSON stored for a game
    Show {
        /// Game slug or UUID
        game: String,
        /// Include full wrapper metadata (game info, audio summary, linked audio NPCs)
        #[arg(long)]
        full: bool,
    },
    /// Sync (replace) a game's dynamic scheme from a JSON file (or '-' for stdin)
    Sync {
        /// Game slug or UUID
        game: String,
        /// Path to scheme JSON file (or '-' for stdin)
        file: PathBuf,
    },
}
