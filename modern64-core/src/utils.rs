use std::{
    fs::{create_dir_all, rename, write},
    path::{Path, PathBuf},
};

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

/// The file `modern64 run` writes for the port to read at startup.
pub fn get_modern64_game_config_path(game: &Game) -> anyhow::Result<PathBuf> {
    let path = get_modern64_game_dir(game)?.join("modern64.json");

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

/// Writes a file through a temporary file renamed over it, so an interrupted
/// write never leaves it half-written.
pub fn write_file_atomic(path: &Path, contents: impl AsRef<[u8]>) -> anyhow::Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);

    write(&tmp, contents).with_context(|| format!("could not write {}", tmp.display()))?;
    rename(&tmp, path).with_context(|| format!("could not replace {}", path.display()))?;

    Ok(())
}
