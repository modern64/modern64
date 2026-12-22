use clap::Parser;

use crate::{
    cli::{Modern64CLIArguments, Modern64CLICommands},
    lookup::lookup,
};

mod cli;
mod display;
mod lookup;

fn main() -> anyhow::Result<()> {
    let args = Modern64CLIArguments::parse();

    match args.command {
        Modern64CLICommands::Install { file } => todo!("Implement installer."),
        Modern64CLICommands::Lookup { file, pretty } => lookup(file, pretty)?,
        Modern64CLICommands::Run { game } => todo!("Implement runtime."),
    }

    Ok(())
}
