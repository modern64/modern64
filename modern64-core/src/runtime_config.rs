use anyhow::Context;
use serde::Serialize;

use crate::{
    game::Game,
    settings::{Framerate, GameSettings, ResolvedGameSettings},
    utils::{get_modern64_game_config_path, write_file_atomic},
};

/// The version of the file's layout. Bump it when the layout changes in a way
/// an older port would misread.
pub const RUNTIME_CONFIG_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RuntimeConfig {
    pub version: u32,
    pub graphics: GraphicsConfig,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GraphicsConfig {
    pub aspect_ratio: AspectRatio,
    pub refresh_rate: RefreshRate,
    /// The framerate for `RefreshRate::Manual`.
    pub refresh_rate_target: u32,
}

/// `ultramodern::renderer::AspectRatio`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AspectRatio {
    /// 4:3, as on the console.
    Original,
    /// Fills the window.
    Expand,
}

/// `ultramodern::renderer::RefreshRate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RefreshRate {
    /// The game's own rate.
    Original,
    /// The display's refresh rate.
    Display,
    /// `refresh_rate_target`.
    Manual,
}

impl From<ResolvedGameSettings> for RuntimeConfig {
    fn from(settings: ResolvedGameSettings) -> Self {
        let aspect_ratio = if settings.widescreen {
            AspectRatio::Expand
        } else {
            AspectRatio::Original
        };

        let refresh_rate = match settings.framerate {
            Framerate::Original => RefreshRate::Original,
            Framerate::Sixty => RefreshRate::Manual,
            Framerate::Display => RefreshRate::Display,
        };

        Self {
            version: RUNTIME_CONFIG_VERSION,
            graphics: GraphicsConfig {
                aspect_ratio,
                refresh_rate,
                refresh_rate_target: 60,
            },
        }
    }
}

impl RuntimeConfig {
    /// The config for a game with these settings. Options the game doesn't
    /// support are left at their defaults.
    pub fn for_game(game: &Game, settings: &GameSettings) -> Self {
        settings.supported_only(&game.features).resolved().into()
    }
}

/// Writes the game's `modern64.json`. The game must be installed.
pub fn write_runtime_config(game: &Game, settings: &GameSettings) -> anyhow::Result<()> {
    let path = get_modern64_game_config_path(game)?;

    let config = RuntimeConfig::for_game(game, settings);
    let mut text =
        serde_json::to_string_pretty(&config).context("could not serialize the game config")?;
    text.push('\n');

    write_file_atomic(&path, text)
}
