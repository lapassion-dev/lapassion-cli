use clap::Subcommand;
use std::path::PathBuf;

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
