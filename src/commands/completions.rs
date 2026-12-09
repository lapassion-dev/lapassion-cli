use crate::args::{Args, CompletionsArgs};
use anyhow::{Context, Result, bail};
use clap::CommandFactory;
use clap_complete::Shell;
use std::{collections::BTreeSet, path::PathBuf};

pub(super) fn run(args: CompletionsArgs) -> Result<()> {
    let mut cmd = Args::command();
    if !args.install {
        clap_complete::generate(args.shell, &mut cmd, "lapassion", &mut std::io::stdout());
        return Ok(());
    }

    let path = install_path(args.shell).with_context(|| {
        format!(
            "--install is supported for zsh, bash, and fish (pipe 'lapassion completions {}' manually)",
            args.shell
        )
    })?;

    let parent = path.parent().context("Invalid completion path")?;
    std::fs::create_dir_all(parent)
        .with_context(|| format!("Creating directory {}", parent.display()))?;

    let mut buf = Vec::new();
    clap_complete::generate(args.shell, &mut cmd, "lapassion", &mut buf);
    std::fs::write(&path, buf)
        .with_context(|| format!("Writing completion script {}", path.display()))?;

    println!("Installed {} completions to {}", args.shell, path.display());
    match args.shell {
        Shell::Zsh => {
            println!("Restart your shell (or run 'rm -f ~/.zcompdump* && exec zsh') to enable Tab completions.");
            println!("Make sure 'fpath=(~/.zsh/completions $fpath)' and 'autoload -Uz compinit && compinit' are in ~/.zshrc.");
        }
        Shell::Bash => {
            println!("Restart your shell to enable Tab completions.");
        }
        Shell::Fish => {
            println!("Fish will load the new completions automatically.");
        }
        _ => bail!("Unsupported shell for --install: {}", args.shell),
    }

    Ok(())
}

pub(super) fn install_path(shell: Shell) -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    match shell {
        Shell::Zsh => Some(home?.join(".zsh/completions/_lapassion")),
        Shell::Bash => {
            let base = std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .or_else(|| home.map(|h| h.join(".local/share")))?;
            Some(base.join("bash-completion/completions/lapassion"))
        }
        Shell::Fish => {
            let base = std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|| home.map(|h| h.join(".config")))?;
            Some(base.join("fish/completions/lapassion.fish"))
        }
        _ => None,
    }
}

pub(super) fn existing_completion_files() -> Vec<PathBuf> {
    let mut found = BTreeSet::new();
    for shell in [Shell::Zsh, Shell::Bash, Shell::Fish] {
        if let Some(path) = install_path(shell)
            && std::fs::symlink_metadata(&path)
                .map(|m| m.is_file() || m.file_type().is_symlink())
                .unwrap_or(false)
        {
            found.insert(path);
        }
    }
    found.into_iter().collect()
}
