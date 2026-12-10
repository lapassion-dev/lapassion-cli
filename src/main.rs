mod archive;
mod args;
mod client;
mod commands;
mod help;
mod input;

use clap::Parser;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    let parsed = args::Args::parse();
    commands::run(parsed).await
}
