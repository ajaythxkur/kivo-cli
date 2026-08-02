use clap::Parser;

mod cli;
mod collections;
mod config;
mod http;
mod project;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = cli::Cli::parse();
    cli.execute().await
}
