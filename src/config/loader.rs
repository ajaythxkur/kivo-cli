use std::{fs, path::PathBuf};

use crate::{
    config::models::{Config, Environment, Environments},
    project::find_project_root,
};

pub struct ConfigManager {
    root: PathBuf,
}

impl ConfigManager {
    pub fn new() -> anyhow::Result<Self> {
        let cwd = std::env::current_dir()?;
        let root = find_project_root(cwd)?;
        Ok(Self { root })
    }

    fn environments_path(&self) -> PathBuf {
        self.root.join(".kivo/environments.toml")
    }

    fn config_path(&self) -> PathBuf {
        self.root.join(".kivo/config.toml")
    }

    fn load_environments(&self) -> anyhow::Result<Environments> {
        let text = fs::read_to_string(self.environments_path())?;

        let envs = if text.is_empty() {
            Environments::new()
        } else {
            toml::from_str::<Environments>(&text)?
        };

        Ok(envs)
    }

    fn save_environments(&self, envs: &Environments) -> anyhow::Result<()> {
        let toml = toml::to_string_pretty(envs)?;
        fs::write(self.environments_path(), toml)?;
        Ok(())
    }

    fn load_config(&self) -> anyhow::Result<Config> {
        let text = fs::read_to_string(self.config_path())?;

        let config = toml::from_str::<Config>(&text)?;

        Ok(config)
    }

    fn save_config(&self, config: &Config) -> anyhow::Result<()> {
        let toml = toml::to_string_pretty(&config)?;

        fs::write(self.config_path(), toml)?;

        Ok(())
    }

    pub fn add_environment(&self, name: &str, url: &str) -> anyhow::Result<()> {
        let mut envs = self.load_environments()?;

        if envs.contains_key(name) {
            anyhow::bail!("Environment '{name}' already exists")
        }

        envs.insert(
            name.to_string(),
            Environment {
                url: url.to_string(),
            },
        );

        self.save_environments(&envs)?;
        Ok(())
    }

    pub fn list_environments(&self) -> anyhow::Result<()> {
        let envs = self.load_environments()?;

        for (name, env) in envs {
            println!("{name} -> {}", env.url);
        }

        Ok(())
    }

    pub fn use_environment(&self, name: &str) -> anyhow::Result<()> {
        let envs = self.load_environments()?;

        match envs.get(name) {
            Some(_) => {
                let mut config = self.load_config()?;
                if &config.current_environment == name {
                    anyhow::bail!("Environment '{name}' is already your current environment");
                }

                config.current_environment = name.to_string();

                self.save_config(&config)?;
            }
            None => anyhow::bail!("Environment '{name}' not found"),
        }
        Ok(())
    }

    pub fn print_current_environment(&self) -> anyhow::Result<()> {
        let config = self.load_config()?;
        println!("Current Environment: '{}'", config.current_environment);
        Ok(())
    }

    pub fn remove_environment(&self, name: &str) -> anyhow::Result<()> {
        let config = self.load_config()?;

        if &config.current_environment == name {
            anyhow::bail!("Cannot delete environment '{name}' as its currently being used")
        }

        let mut envs = self.load_environments()?;

        match envs.remove(name) {
            None => anyhow::bail!("Environment '{name}' not found"),
            Some(_) => {}
        }

        self.save_environments(&envs)?;

        Ok(())
    }

    pub fn current_environment(&self) -> anyhow::Result<Environment> {
        let config = self.load_config()?;
        let envs = self.load_environments()?;

        match envs.get(&config.current_environment) {
            Some(env) => Ok(env.clone()),
            None => anyhow::bail!(
                "Current environment '{}' not found",
                config.current_environment
            ),
        }
    }
}
