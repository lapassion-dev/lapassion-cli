use clap::{Args as ClapArgs, Subcommand};
use std::path::PathBuf;

#[derive(ClapArgs)]
pub struct CloneArgs {
    /// Repository URL (e.g. https://lapassion.dev/alice/mail-app), owner/repo, or repo slug
    pub url: String,
    /// Destination directory (defaults to ./<repo-slug>)
    pub dir: Option<PathBuf>,
    /// Branch or tag to clone (defaults to repository default branch)
    #[arg(short = 'b', long)]
    pub branch: Option<String>,
    /// Name of the remote to register (defaults to 'origin')
    #[arg(short = 'o', long, default_value = "origin")]
    pub origin: String,
}

#[derive(ClapArgs)]
pub struct CommitArgs {
    /// Commit message describing your changes
    #[arg(short = 'm', long)]
    pub message: String,
    /// Working directory inside the repo
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// Immediately push changes to the remote after recording the message
    #[arg(short = 'p', long)]
    pub push: bool,
}

#[derive(ClapArgs)]
pub struct InitArgs {
    pub dir: Option<PathBuf>,
}

#[derive(ClapArgs)]
pub struct PushArgs {
    /// Remote name (defaults to 'origin'), full repo URL, owner/repo, or repo slug
    pub remote: Option<String>,
    /// Commit message for this push
    #[arg(short = 'm', long)]
    pub message: Option<String>,
    /// Target branch (defaults to active local branch)
    #[arg(short = 'b', long)]
    pub branch: Option<String>,
    /// Working directory inside the repo (defaults to current directory)
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// Force push even if the remote has newer changes
    #[arg(short = 'f', long)]
    pub force: bool,
    /// Mirror local directory exactly (delete any remote files missing locally)
    #[arg(long)]
    pub prune: bool,
    /// Skip deleting tracked files that were removed locally
    #[arg(long)]
    pub no_delete: bool,
}

#[derive(ClapArgs)]
pub struct PullArgs {
    /// Remote name (defaults to 'origin'), full repo URL, owner/repo, or repo slug
    pub remote: Option<String>,
    /// Branch to pull (defaults to active local branch)
    #[arg(short = 'b', long)]
    pub branch: Option<String>,
    /// Working directory inside the repo (defaults to current directory)
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// Overwrite uncommitted local modifications if remote files changed
    #[arg(short = 'f', long)]
    pub force: bool,
}

#[derive(ClapArgs)]
pub struct StatusArgs {
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    #[arg(short = 's', long)]
    pub short: bool,
    #[arg(short = 'r', long)]
    pub remote: bool,
}

#[derive(ClapArgs)]
pub struct LogArgs {
    /// Repository URL or owner/repo (defaults to current repo)
    pub repo: Option<String>,
    /// Branch, tag, or commit SHA (defaults to active branch)
    #[arg(long = "ref")]
    pub git_ref: Option<String>,
    /// Filter commits touching a file or directory path
    #[arg(long)]
    pub path: Option<String>,
    /// Maximum commits to show
    #[arg(short = 'n', long, default_value_t = 20)]
    pub limit: usize,
    /// Compact one-line format
    #[arg(long)]
    pub oneline: bool,
}

#[derive(ClapArgs)]
pub struct DiffArgs {
    /// Base ref (omit for local working-tree diff vs remote)
    pub base: Option<String>,
    /// Head ref (defaults to active branch when base is given)
    pub head: Option<String>,
    /// Repository URL or owner/repo (defaults to current repo)
    #[arg(short = 'r', long)]
    pub repo: Option<String>,
    /// Working directory inside the repo
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
}

#[derive(ClapArgs)]
pub struct ShowArgs {
    /// Commit SHA (full or prefix)
    pub sha: String,
    /// Repository URL or owner/repo (defaults to current repo)
    pub repo: Option<String>,
}

#[derive(ClapArgs)]
pub struct BranchArgs {
    /// Repository URL or owner/repo (defaults to current repo)
    #[arg(short = 'r', long)]
    pub repo: Option<String>,
    #[command(subcommand)]
    pub command: Option<BranchAction>,
}

#[derive(Subcommand)]
pub enum BranchAction {
    /// List branches
    List,
    /// Create a new branch on remote
    Create {
        name: String,
        /// Source branch, tag, or commit SHA (defaults to current branch)
        from_ref: Option<String>,
    },
    /// Delete a branch on remote
    #[command(visible_alias = "rm")]
    Delete { name: String },
}

#[derive(ClapArgs)]
pub struct CheckoutArgs {
    /// Branch name to switch to
    pub branch: String,
    /// Create the branch first from the current branch (like git checkout -b)
    #[arg(short = 'b')]
    pub create: bool,
    /// Working directory inside the repo
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    /// Overwrite local modifications when switching
    #[arg(short = 'f', long)]
    pub force: bool,
}

#[derive(ClapArgs)]
pub struct TagArgs {
    /// Repository URL or owner/repo (defaults to current repo)
    #[arg(short = 'r', long)]
    pub repo: Option<String>,
    #[command(subcommand)]
    pub command: Option<TagAction>,
}

#[derive(Subcommand)]
pub enum TagAction {
    /// List tags
    List,
    /// Create a tag pointing to a branch or commit SHA
    Create {
        name: String,
        #[arg(long = "ref")]
        target_ref: Option<String>,
        #[arg(short = 'm', long, default_value = "")]
        message: String,
    },
    /// Delete a tag
    #[command(visible_alias = "rm")]
    Delete { name: String },
}

#[derive(ClapArgs)]
pub struct BlameArgs {
    /// File path inside the repository
    pub path: String,
    /// Branch, tag, or commit SHA
    #[arg(long = "ref")]
    pub git_ref: Option<String>,
    /// Repository URL or owner/repo (defaults to current repo)
    #[arg(short = 'r', long)]
    pub repo: Option<String>,
}

#[derive(ClapArgs)]
pub struct RemoteArgs {
    #[arg(short = 'v', long)]
    pub verbose: bool,
    #[arg(long, default_value = ".")]
    pub dir: PathBuf,
    #[command(subcommand)]
    pub command: Option<RemoteAction>,
}

#[derive(Subcommand)]
pub enum RemoteAction {
    Add { name: String, url: String },
    SetUrl { name: String, url: String },
    GetUrl { name: String },
    #[command(visible_alias = "rm")]
    Remove { name: String },
}

#[derive(Subcommand)]
pub enum SchemeAction {
    Schema,
    Example,
    Validate { file: PathBuf },
    Show { repo: Option<String> },
    Sync { file: PathBuf, repo: Option<String> },
    Image {
        repo: Option<String>,
        #[arg(long)]
        layer: Option<String>,
        #[arg(short = 'o', long)]
        out: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
pub enum TasksAction {
    List {
        repo: Option<String>,
        #[arg(long)]
        status: Option<String>,
    },
    Create {
        title: String,
        #[arg(short = 'r', long)]
        repo: Option<String>,
        #[arg(short = 'd', long, default_value = "")]
        description: String,
        #[arg(long, default_value = "todo")]
        status: String,
        #[arg(long, default_value = "medium")]
        priority: String,
        #[arg(long, default_value = "code")]
        kind: String,
    },
    Move {
        task_id: String,
        status: String,
        #[arg(short = 'r', long)]
        repo: Option<String>,
    },
    Delete {
        task_id: String,
        #[arg(short = 'r', long)]
        repo: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum RepoManageAction {
    List,
    Create {
        name: String,
        #[arg(long, conflicts_with = "private")]
        public: bool,
        #[arg(long, conflicts_with = "public")]
        private: bool,
        #[arg(long)]
        slug: Option<String>,
        #[arg(short = 'd', long, default_value = "")]
        description: String,
    },
    Show { repo: Option<String> },
    Delete {
        repo: String,
        #[arg(short = 'y', long)]
        yes: bool,
    },
}

#[derive(Subcommand)]
pub enum CollaboratorsAction {
    List { repo: Option<String> },
    Invite {
        username: String,
        #[arg(short = 'r', long)]
        repo: Option<String>,
        #[arg(long, default_value = "editor")]
        role: String,
    },
    Remove {
        user: String,
        #[arg(short = 'r', long)]
        repo: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum InvitationsAction {
    List,
    Accept { id: String },
    Decline { id: String },
}
