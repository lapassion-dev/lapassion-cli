use super::completions;
use crate::{args::UninstallArgs, client, input};
use anyhow::{Context, Result, bail};
use serde_json::json;
use std::{
    collections::BTreeSet,
    io::ErrorKind,
    path::{Path, PathBuf},
};

pub(super) fn run(args: UninstallArgs, json_output: bool) -> Result<()> {
    let exe = std::env::current_exe().context("Resolving current executable path")?;
    let symlinks = find_symlinks(&exe);
    let completion_files = completions::existing_completion_files();
    let config_path = if args.keep_config {
        None
    } else {
        client::path().ok().filter(|p| {
            std::fs::symlink_metadata(p)
                .map(|m| m.is_file() || m.file_type().is_symlink())
                .unwrap_or(false)
        })
    };

    if !args.yes {
        if json_output {
            bail!("Pass --yes to confirm uninstall when using --json");
        }
        println!("This will remove:");
        println!("  Binary:     {}", exe.display());
        for link in &symlinks {
            println!("  Symlink:    {}", link.display());
        }
        for comp in &completion_files {
            println!("  Completion: {}", comp.display());
        }
        if let Some(ref cfg) = config_path {
            println!("  Config:     {}", cfg.display());
        }
        let answer = input::prompt("Proceed with uninstall? [y/N]: ")?;
        if !matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes") {
            println!("Uninstall cancelled.");
            return Ok(());
        }
    }

    for link in &symlinks {
        remove_file_with_hint(link, "symlink")?;
    }

    let scheduled_deletion = remove_executable(&exe)?;

    for comp in &completion_files {
        remove_file_with_hint(comp, "completion file")?;
    }

    let mut removed_config: Option<PathBuf> = None;
    if let Some(ref cfg) = config_path {
        remove_file_with_hint(cfg, "config file")?;
        removed_config = Some(cfg.clone());
        if std::env::var_os("LAPASSION_CONFIG").is_none()
            && let Some(parent) = cfg.parent()
            && parent.file_name().is_some_and(|name| name == "lapassion")
        {
            let _ = std::fs::remove_dir(parent);
        }
    }

    if json_output {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "uninstalled": true,
                "binary": exe,
                "symlinks_removed": symlinks,
                "completions_removed": completion_files,
                "config_removed": removed_config,
                "scheduled_deletion": scheduled_deletion,
            }))?
        );
    } else {
        for link in &symlinks {
            println!("Removed symlink:    {}", link.display());
        }
        if scheduled_deletion {
            println!("Scheduled binary removal on exit: {}", exe.display());
        } else {
            println!("Removed binary:     {}", exe.display());
        }
        for comp in &completion_files {
            println!("Removed completion: {}", comp.display());
        }
        if let Some(ref cfg) = removed_config {
            println!("Removed config:     {}", cfg.display());
        }
        println!("lapassion has been uninstalled.");
    }

    Ok(())
}

fn find_symlinks(exe: &Path) -> Vec<PathBuf> {
    let canonical_exe = std::fs::canonicalize(exe).unwrap_or_else(|_| exe.to_path_buf());
    let mut links = BTreeSet::new();

    if let Some(argv0) = std::env::args_os().next() {
        let candidate = PathBuf::from(argv0);
        if candidate.components().count() > 1 && is_symlink_to(&candidate, &canonical_exe) {
            links.insert(candidate);
        }
    }

    if let Some(path_var) = std::env::var_os("PATH") {
        let mut names = BTreeSet::new();
        names.insert(std::ffi::OsString::from(if cfg!(windows) {
            "lapassion.exe"
        } else {
            "lapassion"
        }));
        if let Some(file_name) = exe.file_name() {
            names.insert(file_name.to_os_string());
        }
        for dir in std::env::split_paths(&path_var) {
            for name in &names {
                let candidate = dir.join(name);
                if candidate != exe && is_symlink_to(&candidate, &canonical_exe) {
                    links.insert(candidate);
                }
            }
        }
    }

    links.into_iter().collect()
}

fn is_symlink_to(candidate: &Path, canonical_target: &Path) -> bool {
    std::fs::symlink_metadata(candidate)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
        && std::fs::canonicalize(candidate).ok().as_deref() == Some(canonical_target)
}

fn remove_file_with_hint(path: &Path, label: &str) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == ErrorKind::PermissionDenied => {
            bail!(
                "Permission denied removing {label} {} (try running with elevated privileges)",
                path.display()
            );
        }
        Err(err) => {
            Err(err).with_context(|| format!("Removing {label} {}", path.display()))
        }
    }
}

#[cfg(not(windows))]
fn remove_executable(exe: &Path) -> Result<bool> {
    remove_file_with_hint(exe, "executable")?;
    Ok(false)
}

#[cfg(windows)]
fn remove_executable(exe: &Path) -> Result<bool> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let target = match exe.parent() {
        Some(parent) => {
            let staged = parent.join(format!(".lapassion-uninstall-{}.tmp", std::process::id()));
            if std::fs::rename(exe, &staged).is_ok() {
                staged
            } else {
                exe.to_path_buf()
            }
        }
        None => exe.to_path_buf(),
    };

    Command::new("cmd")
        .args([
            "/C",
            "for /L %i in (1,1,15) do (del /f /q \"%LAPASSION_SELF_DELETE%\" >nul 2>&1 & if not exist \"%LAPASSION_SELF_DELETE%\" exit 0 & ping -n 2 127.0.0.1 >nul)",
        ])
        .env("LAPASSION_SELF_DELETE", &target)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .with_context(|| format!("Scheduling removal of {}", exe.display()))?;

    Ok(true)
}
