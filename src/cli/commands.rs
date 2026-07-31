use clap::{Parser, Subcommand};

use crate::cli::env::EnvCommand;

#[derive(Parser)]
#[command(name = "kivo")]
#[command(version)]
#[command(about = "Developer-first API CLI")]
pub struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Init,
    Env(EnvCommand),
}

impl Cli {
    pub async fn execute(self) -> anyhow::Result<()> {
        match self.command {
            Commands::Init => crate::project::init().await,
            Commands::Env(cmd) => cmd.execute().await,
        }
    }
}
