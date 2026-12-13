use clap::Subcommand;
use std::path::PathBuf;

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
    /// Create a new game studio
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
    /// Sync (upsert) an entire game JSON manifest (chapters + NPCs + global/chapter SFX)
    Sync {
        /// Path to game JSON file (or '-' for stdin)
        file: PathBuf,
    },
    /// Batch synthesize across NPCs, global sounds, chapter sounds, or everything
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
    /// Delete a game studio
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
        /// Override engine (dramabox, indextts2, maya1, chatterbox, chatterbox_turbo, auto)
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
