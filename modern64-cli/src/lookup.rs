use std::{fs::read, path::PathBuf, process::exit};

use modern64_core::{game::Game, lookup::lookup_by_sha1, rom::hash_rom};

use crate::display::game_display;

pub fn lookup(file: PathBuf) -> anyhow::Result<()> {
    // Load ROM into memory.
    let rom_data = read(&file)?;
    // Get SHA1 of read ROM.
    let rom_sha1_hex = hash_rom(rom_data);

    // Lookup against table.
    match lookup_by_sha1(&rom_sha1_hex) {
        Some(game) => {
            game_display(&Game::from(game))?;
        }
        None => {
            eprintln!("Unknown ROM!");
            exit(1);
        }
    }

    Ok(())
}
