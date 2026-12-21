use std::{fs::create_dir_all, path::PathBuf};

use anyhow::Context;
use dirs::data_local_dir;

pub fn get_modern64_data_dir() -> anyhow::Result<PathBuf> {
    let path = data_local_dir()
        .context("could not determine the local data directory")?
        .join("modern64");

    // Create the directory if it does not exist.
    create_dir_all(&path)?;

    Ok(path)
}
