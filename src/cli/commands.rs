use clap::{Parser, Subcommand};

use crate::{cli::env::EnvCommand, collections::{manager::CollectionManager, models::CollectionInvocation, resolver::CollectionResolver}, config::loader::ConfigManager, project};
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
    External(Vec<String>)
}

impl Cli {
    pub async fn execute(self) -> anyhow::Result<()> {
        match self.command {
            Commands::Init => project::init(),
            Commands::Env(cmd) => cmd.execute(),
            Commands::External(args) => {
                let invocation = CollectionInvocation {
                    collection: args[0].clone(),
                    command: args[1].clone(),
                    args: args[2..].to_vec()
                };

                let manager = CollectionManager::new()?;

                let collection = manager.load(&invocation.collection)?;
                let command = CollectionResolver::resolve(&invocation, &collection)?;
                
                let config_manager = ConfigManager::new()?;
                let env = config_manager.current_environment()?;
                
                let response = command.execute(&env.url).await?;
                println!("{:?} {}{}", command.method, env.url, command.path);
                println!("{}", response.status);
                println!("{}", response.body);
                Ok(())
            }
        }
    }
}
