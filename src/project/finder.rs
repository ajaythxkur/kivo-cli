use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::Context;

pub fn init() -> anyhow::Result<()> {
    let root = std::env::current_dir()?;

    let kivo = root.join(".kivo");

    if kivo.exists() {
        println!("✔ `.kivo` already exists");
        return Ok(());
    }

    fs::create_dir(&kivo)?;

    fs::create_dir(kivo.join("collections"))?;

    fs::create_dir(kivo.join("templates"))?;

    fs::write(
        kivo.join("config.toml"),
        r#"current_environment = "local"
default_output = "table"
        "#,
    )?;

    fs::write(kivo.join("environments.toml"), "")?;

    println!("✔ Created `.kivo`");
    Ok(())
}

pub fn find_project_root(start: impl AsRef<Path>) -> anyhow::Result<PathBuf> {
    let mut current = start.as_ref();

    loop {
        if current.join(".kivo").exists() {
            return Ok(current.to_path_buf());
        }

        current = current.parent().context("No .kivo directory found")?;
    }
}
