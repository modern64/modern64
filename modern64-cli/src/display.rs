use modern64_core::game::Game;

pub fn game_display(game: &Game) -> anyhow::Result<()> {
    println!("{}", game.name);

    for hash in &game.rom_hashes {
        println!("{}", hash);
    }

    println!("{}", game.repo);

    Ok(())
}

pub fn game_display_pretty(game: &Game) -> anyhow::Result<()> {
    todo!("Pretty display format for Game type.");
}
