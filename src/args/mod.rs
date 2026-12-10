mod repo;

pub use repo::*;

use crate::help;
use clap::{Args as ClapArgs, Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "lapassion",
    version,
    about = "Git-like CLI for La Passion schema-first repositories, commits, diffs, and Kanban boards",
    arg_required_else_help = true,
    after_help = "Run 'lapassion help' or 'lapassion --help' for the full guide.",
    after_long_help = help::GUIDE
)]
pub struct Args {
    /// Server URL (overrides LAPASSION_POOL_URL / POOL_URL, saved server, and default)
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
    /// Clone a repository by URL (e.g. https://lapassion.dev/alice/mail-app)
    Clone(CloneArgs),
    /// Record a commit message for the next push (or push immediately with --push)
    Commit(CommitArgs),
    /// Push local changes as an atomic commit to the remote (works like git push)
    Push(PushArgs),
    /// Pull remote changes into the local repository (works like git pull)
    Pull(PullArgs),
    /// Show working tree status vs last synced state (works like git status)
    Status(StatusArgs),
    /// Show commit history (works like git log)
    Log(LogArgs),
    /// Show unified diffs (local changes, a commit, or comparing two refs)
    Diff(DiffArgs),
    /// Show a commit's metadata and unified diff (works like git show)
    Show(ShowArgs),
    /// List, create, or delete branches (works like git branch)
    Branch(BranchArgs),
    /// Switch active branch and sync working tree (works like git checkout)
    Checkout(CheckoutArgs),
    /// List, create, or delete tags (works like git tag)
    Tag(TagArgs),
    /// Show line-by-line commit attribution for a file (works like git blame)
    Blame(BlameArgs),
    /// Initialize a local La Passion repository (.lapassion/)
    Init(InitArgs),
    /// Manage remote repository URLs (works like git remote)
    Remote(RemoteArgs),
    /// Read, validate, render (SVG), or sync a repository's multi-layer scheme
    #[command(visible_alias = "board", arg_required_else_help = true)]
    Scheme {
        #[command(subcommand)]
        command: SchemeAction,
    },
    /// Inspect and update repository Kanban tasks (auto-generated from scheme + manual)
    #[command(visible_aliases = ["task", "kanban"], arg_required_else_help = true)]
    Tasks {
        #[command(subcommand)]
        command: TasksAction,
    },
    /// Create, list, inspect, or delete repositories
    #[command(visible_alias = "repos", arg_required_else_help = true)]
    Repo {
        #[command(subcommand)]
        command: RepoManageAction,
    },
    /// Manage repository collaborators
    #[command(visible_alias = "collab", arg_required_else_help = true)]
    Collaborators {
        #[command(subcommand)]
        command: CollaboratorsAction,
    },
    /// View and accept/decline collaborator invitations
    #[command(visible_alias = "invites", arg_required_else_help = true)]
    Invitations {
        #[command(subcommand)]
        command: InvitationsAction,
    },
    /// Authenticate with a personal API key created in Settings (recommended for agents & CI)
    Auth(AuthArgs),
    /// Log into La Passion with username & password and save a private CLI session token
    Login(Credentials),
    /// Show the currently saved server and verify active credentials
    Whoami,
    /// Remove saved API key and CLI session for the selected server
    Logout,
    /// Uninstall the lapassion CLI binary and saved configuration
    Uninstall(UninstallArgs),
    /// Generate or install shell tab completions (zsh, bash, fish, powershell, elvish)
    Completions(CompletionsArgs),
}

#[derive(ClapArgs)]
pub struct AuthArgs {
    #[arg(long, value_name = "KEY")]
    pub key: Option<String>,
    #[arg(long)]
    pub key_stdin: bool,
}

#[derive(ClapArgs)]
pub struct Credentials {
    #[arg(long, value_name = "NAME")]
    pub username: Option<String>,
    #[arg(long)]
    pub password_stdin: bool,
}

#[derive(ClapArgs)]
pub struct UninstallArgs {
    #[arg(long, short = 'y')]
    pub yes: bool,
    #[arg(long)]
    pub keep_config: bool,
}

#[derive(ClapArgs)]
pub struct CompletionsArgs {
    #[arg(value_enum)]
    pub shell: clap_complete::Shell,
    #[arg(long)]
    pub install: bool,
}
