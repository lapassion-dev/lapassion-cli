mod archive;
mod args;
mod client;
mod commands;
mod help;
mod input;

use clap::{Parser, error::ErrorKind};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    let parsed = match args::Args::try_parse() {
        Ok(args) => args,
        Err(err) => {
            if err.kind() == ErrorKind::InvalidSubcommand
                && let Some(raw) = std::env::args().skip(1).find(|a| !a.starts_with('-'))
            {
                if matches!(raw.as_str(), "create" | "index" | "cancel") {
                    let _ = err.print();
                    eprintln!("\n  tip: did you mean 'lapassion project {raw}'?");
                    std::process::exit(err.exit_code());
                }
                if matches!(
                    raw.as_str(),
                    "schema" | "validate" | "game" | "chapter" | "npc" | "sfx" | "export"
                ) {
                    let _ = err.print();
                    eprintln!("\n  tip: did you mean 'lapassion audio {raw}'?");
                    std::process::exit(err.exit_code());
                }
            }
            err.exit();
        }
    };
    commands::run(parsed).await
}
