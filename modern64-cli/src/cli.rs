use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Debug, Clone, Parser)]
pub struct Modern64CLIArguments {
    #[command(subcommand)]
    pub command: Modern64CLICommands,
}

#[derive(Debug, Clone, Subcommand)]
pub enum Modern64CLICommands {
    Lookup {
        file: PathBuf,

        /// Pretty print the game information.
        #[arg(short, long)]
        pretty: bool,
    },
}
