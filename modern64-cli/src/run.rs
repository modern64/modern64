use std::process::exit;

use modern64_core::{game::Game, lookup::lookup_by_internal_name, run::run_game};

pub fn run(game: String) -> anyhow::Result<()> {
    // Lookup against table.
    match lookup_by_internal_name(&game) {
        Some(game) => {
            let game = Game::from(game);
            run_game(&game)?;
        }
        None => {
            eprintln!("Unknown game: {game}");
            exit(1);
        }
    }

    Ok(())
}
