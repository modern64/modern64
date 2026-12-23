use std::process::exit;

use anyhow::bail;
use modern64_core::{
    game::Game,
    lookup::lookup_by_internal_name,
    run::run_game,
    settings::{GameOption, GameSettings, load_settings},
};

use crate::cli::SettingsOverrides;

pub fn run(game: String, overrides: SettingsOverrides) -> anyhow::Result<()> {
    // Lookup against table.
    match lookup_by_internal_name(&game) {
        Some(game) => {
            let game = Game::from(game);
            let mut settings = load_settings()?.game(&game.internal_name);
            apply_overrides(&game, &overrides, &mut settings)?;
            run_game(&game, &settings)?;
        }
        None => {
            eprintln!("Unknown game: {game}");
            exit(1);
        }
    }

    Ok(())
}

fn apply_overrides(
    game: &Game,
    overrides: &SettingsOverrides,
    settings: &mut GameSettings,
) -> anyhow::Result<()> {
    let check = |option: GameOption| {
        if !option.is_supported_by(&game.features) {
            bail!("{} doesn't support the {option} option", game.name);
        }
        Ok(())
    };

    let widescreen = match (overrides.widescreen, overrides.no_widescreen) {
        (true, _) => Some(true),
        (_, true) => Some(false),
        _ => None,
    };
    if let Some(widescreen) = widescreen {
        check(GameOption::Widescreen)?;
        settings.widescreen = Some(widescreen);
    }

    if let Some(framerate) = overrides.framerate {
        check(GameOption::Framerate)?;
        settings.framerate = Some(framerate);
    }

    Ok(())
}
