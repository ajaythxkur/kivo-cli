use clap::Parser;

mod cli;
mod config;
mod errors;
mod project;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = cli::Cli::parse();

    cli.execute().await
}
