use clap::Parser;

use crate::cli::Modern64CLIArguments;

mod cli;
mod display;
mod lookup;

fn main() -> anyhow::Result<()> {
    let args = Modern64CLIArguments::parse();
    println!("{:?}", args);

    Ok(())
}
