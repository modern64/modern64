use std::{
    collections::BTreeMap,
    fs::{read_to_string, rename, write},
    io::ErrorKind,
    path::Path,
};

use anyhow::{Context, bail};
use serde::{Deserialize, Serialize};

use crate::utils::get_modern64_settings_path;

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

/// One game's settings. `None` means the default.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widescreen: Option<bool>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub framerate: Option<Framerate>,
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

    // Write a temporary file and rename it over the old one, so an interrupted
    // write never leaves a half-written settings file.
    let tmp = path.with_extension("toml.tmp");
    write(&tmp, text).with_context(|| format!("could not write {}", tmp.display()))?;
    rename(&tmp, path).with_context(|| format!("could not replace {}", path.display()))?;

    Ok(())
}
