use clap::{Parser, Subcommand};

use crate::{
    cli::env::EnvCommand,
    collections::{
        invocation::CollectionInvocation, manager::CollectionManager, resolver::CollectionResolver,
    },
    config::loader::ConfigManager,
    http::{builder::RequestBuilder, client::HttpClient, printer::ResponsePrinter},
    project,
};
#[derive(Parser)]
#[command(name = "kivo")]
#[command(version)]
#[command(about = "Developer-first API CLI")]
#[command(allow_external_subcommands = true)]
pub struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Init,
    Env(EnvCommand),
    #[command(external_subcommand)]
    External(Vec<String>),
}

impl Cli {
    pub async fn execute(self) -> anyhow::Result<()> {
        match self.command {
            Commands::Init => project::init(),
            Commands::Env(cmd) => cmd.execute(),
            Commands::External(args) => {
                let invocation = CollectionInvocation::from_args(&args)?;
                let manager = CollectionManager::new()?;

                let collection = manager.load(&invocation.collection)?;
                let command = CollectionResolver::resolve(&invocation, &collection)?;

                let config_manager = ConfigManager::new()?;
                let env = config_manager.current_environment()?;

                let request = RequestBuilder::build(command, &invocation, &env.url)?;

                let http_client = HttpClient::new();

                let response = http_client.execute(&request).await?;

                ResponsePrinter::print(response);

                Ok(())
            }
        }
    }
}
