use std::process::Command;

use anyhow::{Context, bail};

use crate::{
    game::Game, runtime_config::write_runtime_config, settings::GameSettings,
    utils::get_modern64_game_dir,
};

/// Runs an installed game with these settings.
pub fn run_game(game: &Game, settings: &GameSettings) -> anyhow::Result<()> {
    let game_dir = get_modern64_game_dir(game)?;
    let script = game_dir.join("play.sh");

    if !script.is_file() {
        bail!(
            "could not find {} (is {} installed?)",
            script.display(),
            game.name
        );
    }

    // The game reads its settings from this file at startup.
    write_runtime_config(game, settings)?;

    let status = Command::new("bash")
        .arg(&script)
        .current_dir(&game_dir)
        .status()
        .context("could not run the play script (is bash installed?)")?;

    if !status.success() {
        bail!("play script failed ({status})");
    }

    Ok(())
}
