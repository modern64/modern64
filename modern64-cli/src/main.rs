use clap::Parser;

use crate::{
    cli::{Modern64CLIArguments, Modern64CLICommands},
    config::config,
    install::install,
    lookup::lookup,
    run::run,
};

mod cli;
mod config;
mod display;
mod install;
mod lookup;
mod run;

fn main() -> anyhow::Result<()> {
    let args = Modern64CLIArguments::parse();

    match args.command {
        Modern64CLICommands::Config {
            game,
            option,
            value,
            reset,
        } => config(game, option, value, reset)?,
        Modern64CLICommands::Install { file } => install(file)?,
        Modern64CLICommands::Lookup { file, pretty } => lookup(file, pretty)?,
        Modern64CLICommands::Run { game, overrides } => run(game, overrides)?,
    }

    Ok(())
}
