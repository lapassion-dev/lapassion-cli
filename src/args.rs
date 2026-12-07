use crate::help;
use clap::{Args as ClapArgs, Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "lapassion",
    version,
    about = "Unified CLI for La Passion Pool (code indexing/audits and game audio studio)",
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
    /// Output machine-readable JSON (supported by auth & audio commands)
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
    /// Manage and index code refactor/audit projects (create, index, cancel)
    #[command(arg_required_else_help = true)]
    Project {
        #[command(subcommand)]
        command: ProjectAction,
    },
    /// Manage Game Audio Studio games, chapters, NPCs, voices, SFX, and exports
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

#[derive(Subcommand)]
pub enum AudioAction {
    /// Inspect JSON schema and canonical example for LLM agents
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
    Game {
        #[command(subcommand)]
        command: GameAction,
    },
    /// Manage chapters inside a game
    Chapter {
        #[command(subcommand)]
        command: ChapterAction,
    },
    /// Manage NPCs, portraits, voice references, audio takes, and AI voice generation
    Npc {
        #[command(subcommand)]
        command: NpcAction,
    },
    /// Manage global and chapter sound effects (SFX) via Stable Audio 3 / MMAudio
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
}

#[derive(Subcommand)]
pub enum SchemaAction {
    /// Print the full JSON schema and notes for agents
    Show,
    /// Print a complete multi-chapter game example JSON
    Example,
}

#[derive(Subcommand)]
pub enum GameAction {
    /// List all games
    List,
    /// Create a new game
    Create {
        name: String,
        #[arg(long)]
        slug: Option<String>,
        #[arg(long, default_value = "")]
        description: String,
        #[arg(long, default_value = "ogg")]
        format: String,
    },
    /// Show full workspace JSON for a game
    Show {
        /// Game slug or UUID
        game: String,
    },
    /// Sync (upsert) an entire game JSON manifest (chapters + NPCs + global/chapter sounds)
    Sync {
        /// Path to game JSON file (or '-' for stdin)
        file: PathBuf,
    },
    /// Global generate across NPCs, global sounds, chapter sounds, or everything
    Generate {
        /// Game slug or UUID
        game: String,
        /// Scope: all, npcs, sounds, global_sounds, chapter
        #[arg(long, default_value = "all")]
        scope: String,
        /// Chapter slug or UUID (required when --scope chapter)
        #[arg(long)]
        chapter: Option<String>,
        /// Only generate items missing active audio (omit to regenerate everything in scope)
        #[arg(long)]
        only_missing: bool,
        /// Override voice engine (dramabox, indextts2, chatterbox, chatterbox_turbo, maya1, auto)
        #[arg(long)]
        voice_engine: Option<String>,
        /// Override SFX engine (stable_audio_3, mmaudio, auto)
        #[arg(long)]
        sfx_engine: Option<String>,
    },
    /// Cancel all active/queued jobs in a game (or scoped to npcs/sounds/global_sounds/chapter)
    Cancel {
        /// Game slug or UUID
        game: String,
        /// Scope: all, npcs, sounds, global_sounds, chapter
        #[arg(long, default_value = "all")]
        scope: String,
        /// Optional chapter slug or UUID when --scope chapter
        #[arg(long)]
        chapter: Option<String>,
    },
    /// Delete a game
    Delete {
        /// Game slug or UUID
        game: String,
    },
}

#[derive(Subcommand)]
pub enum ChapterAction {
    /// List chapters in a game
    List {
        #[arg(long)]
        game: String,
    },
    /// Create a chapter in a game
    Create {
        #[arg(long)]
        game: String,
        title: String,
        #[arg(long)]
        slug: Option<String>,
        #[arg(long, default_value = "")]
        description: String,
        #[arg(long)]
        order: Option<i32>,
    },
    /// Delete a chapter by UUID
    Delete { id: uuid::Uuid },
}

#[derive(Subcommand)]
pub enum NpcAction {
    /// List NPCs in a chapter
    List {
        #[arg(long)]
        game: String,
        /// Chapter slug or UUID
        #[arg(long)]
        chapter: String,
    },
    /// Show full NPC JSON
    Show {
        #[arg(long)]
        game: String,
        #[arg(long)]
        chapter: String,
        /// Character key (slug) or UUID
        npc: String,
    },
    /// Upsert an NPC from a JSON file (or '-' for stdin)
    Upsert {
        #[arg(long)]
        game: String,
        #[arg(long)]
        chapter: String,
        /// JSON file containing { character_key, name, role, description, config }
        file: PathBuf,
    },
    /// Upload a portrait image for an NPC (png, jpg, webp, gif, svg)
    Portrait {
        #[arg(long)]
        game: String,
        #[arg(long)]
        chapter: String,
        #[arg(long)]
        npc: String,
        image: PathBuf,
        /// Do not propagate portrait to same character_key in other chapters
        #[arg(long)]
        no_propagate: bool,
    },
    /// Upload a speaker reference audio clip for an NPC
    VoiceRef {
        #[arg(long)]
        game: String,
        #[arg(long)]
        chapter: String,
        #[arg(long)]
        npc: String,
        audio: PathBuf,
        #[arg(long)]
        no_propagate: bool,
    },
    /// Upload an audio file directly for a specific line_id
    UploadAudio {
        #[arg(long)]
        game: String,
        #[arg(long)]
        chapter: String,
        #[arg(long)]
        npc: String,
        #[arg(long)]
        line: String,
        #[arg(long, default_value = "")]
        group: String,
        audio: PathBuf,
    },
    /// Enqueue AI voice generation jobs on connected GPU miners
    Generate {
        #[arg(long)]
        game: String,
        #[arg(long)]
        chapter: String,
        #[arg(long)]
        npc: String,
        /// Optional single line_id; omit to batch generate all lines for this NPC
        #[arg(long)]
        line: Option<String>,
        /// Only generate unvoiced lines (batch mode)
        #[arg(long)]
        only_missing: bool,
        /// Override engine (indextts2, dramabox, maya1, chatterbox, chatterbox_turbo, auto)
        #[arg(long)]
        engine: Option<String>,
    },
    /// Cancel all queued/running jobs for an NPC
    Cancel {
        #[arg(long)]
        game: String,
        #[arg(long)]
        chapter: String,
        #[arg(long)]
        npc: String,
    },
    /// Delete an NPC from a chapter
    Delete {
        #[arg(long)]
        game: String,
        #[arg(long)]
        chapter: String,
        npc: String,
    },
}

#[derive(Subcommand)]
pub enum SfxAction {
    /// List global and chapter sound effects in a game
    List {
        #[arg(long)]
        game: String,
        /// Optional chapter slug or UUID; omit for all sounds (or pass 'global' for global only)
        #[arg(long)]
        chapter: Option<String>,
    },
    /// Create or update a sound effect (global by default, or attach --chapter)
    Upsert {
        #[arg(long)]
        game: String,
        #[arg(long)]
        chapter: Option<String>,
        #[arg(long)]
        key: Option<String>,
        #[arg(long)]
        name: String,
        #[arg(long, default_value = "general")]
        category: String,
        #[arg(long, default_value = "")]
        prompt: String,
        #[arg(long, default_value = "music, speech, singing, voice")]
        negative_prompt: String,
        #[arg(long, default_value = "")]
        description: String,
        #[arg(long, default_value_t = 3.0)]
        duration: f32,
        /// Relative loudness in dB (-36.0 to +12.0, applied on export & preview)
        #[arg(long, default_value_t = 0.0, allow_hyphen_values = true)]
        volume_db: f32,
        #[arg(long)]
        loopable: bool,
        #[arg(long, default_value = "auto")]
        engine: String,
    },
    /// Set a sound effect's calibrated volume in dB (-36.0 to +12.0)
    SetVolume {
        #[arg(long)]
        game: String,
        #[arg(long)]
        chapter: Option<String>,
        #[arg(long)]
        sound: String,
        /// Loudness adjustment in dB (-36.0 to +12.0)
        #[arg(long, allow_hyphen_values = true)]
        volume_db: f32,
    },
    /// Upload an audio file directly for a sound effect
    UploadAudio {
        #[arg(long)]
        game: String,
        #[arg(long)]
        chapter: Option<String>,
        #[arg(long)]
        sound: String,
        audio: PathBuf,
    },
    /// Attach a reference video file OR YouTube/video URL for MMAudio video-to-foley synthesis
    VideoRef {
        #[arg(long)]
        game: String,
        #[arg(long)]
        chapter: Option<String>,
        #[arg(long)]
        sound: String,
        /// YouTube or direct HTTP(S) video URL (alternative to local file)
        #[arg(long)]
        url: Option<String>,
        /// Optional start timestamp in seconds when fetching from --url
        #[arg(long)]
        start: Option<f32>,
        /// Optional clip duration in seconds (0.5-30.0) when fetching from --url
        #[arg(long)]
        duration: Option<f32>,
        /// Local video file path (omit when using --url)
        video: Option<PathBuf>,
    },
    /// Enqueue AI SFX generation (Stable Audio 3 / MMAudio)
    Generate {
        #[arg(long)]
        game: String,
        #[arg(long)]
        chapter: Option<String>,
        #[arg(long)]
        sound: String,
        #[arg(long)]
        prompt: Option<String>,
        #[arg(long)]
        duration: Option<f32>,
        #[arg(long)]
        engine: Option<String>,
    },
    /// Cancel all queued/running jobs for a sound effect
    Cancel {
        #[arg(long)]
        game: String,
        #[arg(long)]
        chapter: Option<String>,
        #[arg(long)]
        sound: String,
    },
    /// Delete a sound effect
    Delete {
        #[arg(long)]
        game: String,
        #[arg(long)]
        chapter: Option<String>,
        sound: String,
    },
}
