use clap::Parser;

mod cli;
mod config;
mod project;
mod collections;
mod http;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = cli::Cli::parse();
    cli.execute().await
}
