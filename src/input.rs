use anyhow::Result;
use std::io::{self, Write};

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
