use crate::config::loader::ConfigManager;

#[derive(clap::Args)]
pub struct EnvCommand {
    #[command(subcommand)]
    command: EnvSubcommand,
}

#[derive(clap::Subcommand)]
pub enum EnvSubcommand {
    Add { name: String, url: String },
    List,
    Use { name: String },
    Remove { name: String },
    Current,
}

impl EnvCommand {
    pub async fn execute(self) -> anyhow::Result<()> {
        let manager = ConfigManager::new()?;

        match &self.command {
            EnvSubcommand::Add { name, url } => {
                manager.add_environment(name, url)?;
                println!("✓ Added environment '{}'", name);
            }
            EnvSubcommand::List => manager.list_environments()?,
            EnvSubcommand::Use { name } => {
                manager.use_environment(name)?;
                println!("✓ Using environment '{}'", name);
            }
            EnvSubcommand::Current => manager.current_environment()?,
            EnvSubcommand::Remove { name } => {
                manager.remove_environment(name)?;
                println!("✓ Removed environment '{}'", name);
            }
        }

        Ok(())
    }
}
