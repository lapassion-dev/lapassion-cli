use anyhow::{Context, Result};
use std::{
    io::{self, Write},
    path::PathBuf,
};

pub fn prompt(label: &str) -> Result<String> {
    print!("{label}");
    io::stdout().flush()?;
    let mut value = String::new();
    io::stdin().read_line(&mut value)?;
    Ok(value.trim_end_matches(['\n', '\r']).to_owned())
}

pub fn password(stdin: bool, label: &str) -> Result<String> {
    if stdin {
        let mut value = String::new();
        io::stdin().read_line(&mut value)?;
        Ok(value.trim_end_matches(['\n', '\r']).to_owned())
    } else {
        Ok(rpassword::prompt_password(label)?)
    }
}

pub fn project_root() -> Result<PathBuf> {
    std::env::current_dir()?
        .canonicalize()
        .context("Reading current project folder")
}
