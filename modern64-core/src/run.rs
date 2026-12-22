use std::process::Command;

use anyhow::{Context, bail};

use crate::{game::Game, utils::get_modern64_game_dir};

pub fn run_game(game: &Game) -> anyhow::Result<()> {
    let game_dir = get_modern64_game_dir(game)?;
    let script = game_dir.join("play.sh");

    if !script.is_file() {
        bail!(
            "could not find {} (is {} installed?)",
            script.display(),
            game.name
        );
    }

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
