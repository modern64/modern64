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
    print_underlined(&game.name)?;
    println!();

    println!("Repo:");
    println!("{}", game.repo);
    println!();

    println!("Accepted Hashes:");
    for hash in &game.rom_hashes {
        println!("{}", hash);
    }

    Ok(())
}

// Helper function to print underlined strings.
fn print_underlined(text: &str) -> anyhow::Result<()> {
    println!("{}", text);
    println!("{}", "-".repeat(text.chars().count()));

    Ok(())
}
