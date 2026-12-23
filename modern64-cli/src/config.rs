use std::process::exit;

use anyhow::bail;
use modern64_core::{
    lookup::lookup_by_internal_name,
    settings::{GameOption, GameSettings, load_settings, save_settings},
};

pub fn config(
    game: String,
    option: Option<String>,
    value: Option<String>,
    reset: bool,
) -> anyhow::Result<()> {
    // Lookup against table. Settings are keyed by the table's spelling of the
    // name, whatever case was typed.
    let Some(game_data) = lookup_by_internal_name(&game) else {
        eprintln!("Unknown game: {game}");
        exit(1);
    };
    let name = game_data.internal_name;

    let option: Option<GameOption> = option.map(|o| o.parse()).transpose()?;

    // Resetting stays allowed, so a setting left from a hand edit (or from
    // before a game lost a feature) can still be cleared.
    if let Some(option) = option
        && !reset
        && !option.is_supported_by(game_data.features)
    {
        bail!("{} doesn't support the {option} option", game_data.name);
    }

    let mut settings = load_settings()?;
    let mut game_settings = settings.game(name);

    match (option, value) {
        // Reset the whole game.
        (None, _) if reset => {
            settings.reset_game(name);
            save_settings(&settings)?;
            println!("Reset all {name} settings to the defaults.");
        }
        // Show every option.
        (None, _) => {
            let mut options = GameOption::supported_by(game_data.features).peekable();
            if options.peek().is_none() {
                println!("{} has no settings.", game_data.name);
            }
            for option in options {
                print_option(&game_settings, option);
            }
        }
        // Reset one option.
        (Some(option), _) if reset => {
            game_settings.unset(option);
            settings.set_game(name, game_settings.clone());
            save_settings(&settings)?;
            print_option(&game_settings, option);
        }
        // Show one option.
        (Some(option), None) => print_option(&game_settings, option),
        // Set one option.
        (Some(option), Some(value)) => {
            game_settings.set(option, &value)?;
            settings.set_game(name, game_settings.clone());
            save_settings(&settings)?;
            print_option(&game_settings, option);
        }
    }

    Ok(())
}

fn print_option(game_settings: &GameSettings, option: GameOption) {
    let value = game_settings.resolved().get(option);

    if game_settings.get(option).is_some() {
        println!("{option} = {value}");
    } else {
        println!("{option} = {value} (default)");
    }
}
