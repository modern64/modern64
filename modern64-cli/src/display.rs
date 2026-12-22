use modern64_core::game::Game;

pub fn game_display(game: &Game) -> anyhow::Result<()> {
    println!("{}", game.internal_name);
    println!("{}", game.name);

    for hash in &game.rom_hashes {
        println!("{}", hash);
    }

    println!("{}", game.repo);

    Ok(())
}

pub fn game_display_pretty(game: &Game) -> anyhow::Result<()> {
    let header = format!("{} ({})", game.name, game.internal_name);
    print_underlined(&header)?;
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
