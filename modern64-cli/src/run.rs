use std::process::exit;

use modern64_core::{
    game::Game, lookup::lookup_by_internal_name, run::run_game, settings::load_settings,
};

pub fn run(game: String) -> anyhow::Result<()> {
    // Lookup against table.
    match lookup_by_internal_name(&game) {
        Some(game) => {
            let game = Game::from(game);
            let settings = load_settings()?.game(&game.internal_name);
            run_game(&game, &settings)?;
        }
        None => {
            eprintln!("Unknown game: {game}");
            exit(1);
        }
    }

    Ok(())
}
