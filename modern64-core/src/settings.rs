use std::{
    collections::BTreeMap, fmt, fs::read_to_string, io::ErrorKind, path::Path, str::FromStr,
};

use anyhow::{Context, bail};
use modern64_data::Feature;
use serde::{Deserialize, Serialize};

use crate::utils::{get_modern64_settings_path, write_file_atomic};

/// The version of the file's layout. Bump it when the layout changes.
pub const SETTINGS_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    #[serde(default = "current_version")]
    pub version: u32,

    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub games: BTreeMap<String, GameSettings>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: SETTINGS_VERSION,
            games: BTreeMap::new(),
        }
    }
}

impl Settings {
    /// A game's settings: empty if the file has no section for it.
    pub fn game(&self, internal_name: &str) -> GameSettings {
        self.games.get(internal_name).cloned().unwrap_or_default()
    }

    /// Replaces a game's settings. Empty settings remove its section.
    pub fn set_game(&mut self, internal_name: &str, settings: GameSettings) {
        if settings.is_empty() {
            self.games.remove(internal_name);
        } else {
            self.games.insert(internal_name.to_owned(), settings);
        }
    }

    /// Puts a game back to its defaults. Returns whether it had any settings.
    pub fn reset_game(&mut self, internal_name: &str) -> bool {
        self.games.remove(internal_name).is_some()
    }
}

/// The options a game can have, by the names used in the file and the CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameOption {
    Widescreen,
    Framerate,
}

impl GameOption {
    pub const ALL: &[GameOption] = &[GameOption::Widescreen, GameOption::Framerate];

    pub fn name(self) -> &'static str {
        match self {
            GameOption::Widescreen => "widescreen",
            GameOption::Framerate => "framerate",
        }
    }

    /// The values the option takes, for help and error messages.
    pub fn accepted_values(self) -> &'static str {
        match self {
            GameOption::Widescreen => "true or false",
            GameOption::Framerate => "original, 60 or display",
        }
    }

    /// The feature a game must support for the option to be offered.
    pub fn feature(self) -> Feature {
        match self {
            GameOption::Widescreen => Feature::Widescreen,
            GameOption::Framerate => Feature::HighFramerate,
        }
    }

    pub fn is_supported_by(self, features: &[Feature]) -> bool {
        features.contains(&self.feature())
    }

    /// The options a game with these features offers.
    pub fn supported_by(features: &[Feature]) -> impl Iterator<Item = GameOption> + '_ {
        GameOption::ALL
            .iter()
            .copied()
            .filter(|option| option.is_supported_by(features))
    }
}

impl fmt::Display for GameOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for GameOption {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        GameOption::ALL
            .iter()
            .copied()
            .find(|option| option.name() == s)
            .with_context(|| {
                let names: Vec<_> = GameOption::ALL.iter().map(|o| o.name()).collect();
                format!("unknown option \"{s}\" (options: {})", names.join(", "))
            })
    }
}

/// One game's settings. `None` means the default.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widescreen: Option<bool>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub framerate: Option<Framerate>,
}

impl GameSettings {
    /// True if every option is the default.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// The option's value as text, or `None` if it is the default.
    pub fn get(&self, option: GameOption) -> Option<String> {
        match option {
            GameOption::Widescreen => self.widescreen.map(|v| v.to_string()),
            GameOption::Framerate => self.framerate.map(|v| v.to_string()),
        }
    }

    /// Sets an option from text, as typed in the CLI.
    pub fn set(&mut self, option: GameOption, value: &str) -> anyhow::Result<()> {
        let invalid = || {
            format!(
                "invalid value \"{value}\" for {option} (expected {})",
                option.accepted_values()
            )
        };

        match option {
            GameOption::Widescreen => {
                self.widescreen = Some(value.parse().ok().with_context(invalid)?);
            }
            GameOption::Framerate => {
                self.framerate = Some(value.parse().ok().with_context(invalid)?);
            }
        }

        Ok(())
    }

    /// Puts one option back to its default.
    pub fn unset(&mut self, option: GameOption) {
        match option {
            GameOption::Widescreen => self.widescreen = None,
            GameOption::Framerate => self.framerate = None,
        }
    }

    /// The settings without the options a game with these features doesn't
    /// support: those go back to their defaults.
    pub fn supported_only(&self, features: &[Feature]) -> GameSettings {
        let mut settings = self.clone();
        for &option in GameOption::ALL {
            if !option.is_supported_by(features) {
                settings.unset(option);
            }
        }
        settings
    }

    /// The settings with every default filled in.
    pub fn resolved(&self) -> ResolvedGameSettings {
        ResolvedGameSettings {
            widescreen: self.widescreen.unwrap_or_default(),
            framerate: self.framerate.unwrap_or_default(),
        }
    }
}

/// A game's settings with the defaults filled in: what the game runs with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolvedGameSettings {
    pub widescreen: bool,
    pub framerate: Framerate,
}

impl ResolvedGameSettings {
    /// The option's value as text.
    pub fn get(&self, option: GameOption) -> String {
        match option {
            GameOption::Widescreen => self.widescreen.to_string(),
            GameOption::Framerate => self.framerate.to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Framerate {
    /// The game's own rate, no interpolation.
    #[default]
    #[serde(rename = "original")]
    Original,
    /// Interpolated to 60 FPS.
    #[serde(rename = "60")]
    Sixty,
    /// Interpolated to the display's refresh rate.
    #[serde(rename = "display")]
    Display,
}

impl Framerate {
    pub const ALL: &[Framerate] = &[Framerate::Original, Framerate::Sixty, Framerate::Display];

    /// The name used in the file and the CLI (matches the serde names above).
    pub fn name(self) -> &'static str {
        match self {
            Framerate::Original => "original",
            Framerate::Sixty => "60",
            Framerate::Display => "display",
        }
    }
}

impl fmt::Display for Framerate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for Framerate {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        Framerate::ALL
            .iter()
            .copied()
            .find(|framerate| framerate.name() == s)
            .with_context(|| format!("unknown framerate \"{s}\""))
    }
}

fn current_version() -> u32 {
    SETTINGS_VERSION
}

/// Reads the settings file. A missing file gives the default settings.
pub fn load_settings() -> anyhow::Result<Settings> {
    load_settings_from(&get_modern64_settings_path()?)
}

/// Writes the settings file, creating it if needed.
pub fn save_settings(settings: &Settings) -> anyhow::Result<()> {
    save_settings_to(settings, &get_modern64_settings_path()?)
}

pub fn load_settings_from(path: &Path) -> anyhow::Result<Settings> {
    let text = match read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Settings::default()),
        Err(e) => return Err(e).with_context(|| format!("could not read {}", path.display())),
    };

    let settings: Settings =
        toml::from_str(&text).with_context(|| format!("could not parse {}", path.display()))?;

    if settings.version > SETTINGS_VERSION {
        bail!(
            "{} is from a newer Modern64 (settings version {}, this one reads up to {})",
            path.display(),
            settings.version,
            SETTINGS_VERSION
        );
    }

    Ok(settings)
}

pub fn save_settings_to(settings: &Settings, path: &Path) -> anyhow::Result<()> {
    let text = toml::to_string(settings).context("could not serialize the settings")?;

    write_file_atomic(path, text)
}
