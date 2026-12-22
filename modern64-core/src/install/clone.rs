use git2::Repository;

use crate::{game::Game, utils::get_modern64_repos_dir};

pub fn clone_game_repo(game: &Game) -> anyhow::Result<()> {
    let path = get_modern64_repos_dir()?.join(&game.internal_name);
    Repository::clone(&game.repo, path)?;

    Ok(())
}
