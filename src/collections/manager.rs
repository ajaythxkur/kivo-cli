use std::{fs, path::PathBuf};

use crate::{collections::models::Collection, project};

pub struct CollectionManager {
    root: PathBuf
}

impl CollectionManager {
    pub fn new() -> anyhow::Result<Self> {
        let cwd = std::env::current_dir()?;
        let root = project::find_project_root(cwd)?;
        Ok(Self { root })
    }

    pub fn load(self, name: &str) -> anyhow::Result<Collection> {
        let path = self
            .root
            .join(".kivo")
            .join("collections")
            .join(&format!("{name}.yaml"));

        if !path.exists() {
            anyhow::bail!("Collection '{name}' not found");
        }

        let text = fs::read_to_string(path)?;
        
        let collection = serde_yaml::from_str::<Collection>(&text)?;

        Ok(collection)
    }
}