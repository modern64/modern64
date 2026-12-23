use std::path::PathBuf;

use clap::{
    Args, Parser, Subcommand,
    builder::{PossibleValuesParser, TypedValueParser},
};
use modern64_core::settings::Framerate;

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
    /// Play an installed game.
    Run {
        /// The game's internal name (sm64, oot).
        game: String,

        #[command(flatten)]
        overrides: SettingsOverrides,
    },
}

// Settings for one run, on top of the saved ones. They are not saved. (Not a
// doc comment: clap would use it as the run command's description.)
#[derive(Debug, Clone, Args)]
#[command(next_help_heading = "Settings for this run (not saved)")]
pub struct SettingsOverrides {
    /// Play in widescreen.
    #[arg(long, conflicts_with = "no_widescreen")]
    pub widescreen: bool,

    /// Play in 4:3.
    #[arg(long)]
    pub no_widescreen: bool,

    /// The framerate to interpolate to.
    #[arg(
        long,
        value_parser = PossibleValuesParser::new(Framerate::ALL.iter().map(|f| f.name()))
            .map(|name| name.parse::<Framerate>().expect("a listed framerate")),
    )]
    pub framerate: Option<Framerate>,
}
