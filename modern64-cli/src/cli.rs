use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Debug, Clone, Parser)]
pub struct Modern64CLIArguments {
    #[command(subcommand)]
    pub command: Modern64CLICommands,
}

#[derive(Debug, Clone, Subcommand)]
pub enum Modern64CLICommands {
    /// Show or change a game's settings.
    ///
    /// With only a game, shows all its settings. With an option, shows that
    /// option. With an option and a value, sets it.
    Config {
        /// The game's internal name (sm64, oot).
        game: String,

        /// The setting to show or change (widescreen, framerate).
        option: Option<String>,

        /// The value to set it to.
        value: Option<String>,

        /// Put the option, or every option of the game, back to the default.
        #[arg(short, long, conflicts_with = "value")]
        reset: bool,
    },
    Install {
        file: PathBuf,
    },
    Lookup {
        file: PathBuf,

        /// Pretty print the game information.
        #[arg(short, long)]
        pretty: bool,
    },
    Run {
        game: String,
    },
}
