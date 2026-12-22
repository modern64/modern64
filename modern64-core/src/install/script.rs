use std::{path::Path, process::Command};

use anyhow::{Context, bail};

use crate::{game::Game, utils::get_modern64_repos_dir};

pub fn run_install_script(game: &Game, rom: &Path) -> anyhow::Result<()> {
    let repo_dir = get_modern64_repos_dir()?.join(&game.internal_name);
    let script = repo_dir.join("install.sh");

    // The script changes directory before using the ROM path, so make it absolute.
    let rom = rom
        .canonicalize()
        .with_context(|| format!("could not resolve ROM path {}", rom.display()))?;

    let status = Command::new("bash")
        .arg(&script)
        .arg(&rom)
        .current_dir(&repo_dir)
        .status()
        .context("could not run the install script (is bash installed?)")?;

    if !status.success() {
        bail!("install script failed ({status})");
    }

    Ok(())
}
