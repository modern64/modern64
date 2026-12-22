use std::{fs::read, path::PathBuf, process::exit};

use modern64_core::{
    game::Game,
    install::{clone::clone_game_repo, script::run_install_script},
    lookup::lookup_by_sha1,
    rom::hash_rom,
};

pub fn install(file: PathBuf) -> anyhow::Result<()> {
    // Load ROM into memory.
    let rom_data = read(&file)?;
    // Get SHA1 of read ROM.
    let rom_sha1_hex = hash_rom(rom_data);

    // Lookup against table.
    match lookup_by_sha1(&rom_sha1_hex) {
        Some(game) => {
            let game = Game::from(game);
            clone_game_repo(&game)?;
            run_install_script(&game, &file)?;
        }
        None => {
            eprintln!("Unknown ROM!");
            exit(1);
        }
    }

    Ok(())
}
