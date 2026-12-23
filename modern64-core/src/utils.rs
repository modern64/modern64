use std::{fs::create_dir_all, path::PathBuf};

use anyhow::Context;
use dirs::data_local_dir;

use crate::game::Game;

pub fn get_modern64_data_dir() -> anyhow::Result<PathBuf> {
    let path = data_local_dir()
        .context("could not determine the local data directory")?
        .join("modern64");

    // Create the directory if it does not exist.
    create_dir_all(&path)?;

    Ok(path)
}

pub fn get_modern64_game_dir(game: &Game) -> anyhow::Result<PathBuf> {
    let path = get_modern64_data_dir()?.join(&game.internal_name);

    Ok(path)
}

pub fn get_modern64_settings_path() -> anyhow::Result<PathBuf> {
    let path = get_modern64_data_dir()?.join("settings.toml");

    Ok(path)
}

pub fn get_modern64_repos_dir() -> anyhow::Result<PathBuf> {
    let path = get_modern64_data_dir()?.join("repos");

    Ok(path)
}
