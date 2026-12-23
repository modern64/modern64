pub mod data;

#[derive(Debug)]
pub struct GameData {
    pub internal_name: &'static str,
    pub name: &'static str,
    pub rom_hashes: &'static [&'static str],
    pub repo: &'static str,
    /// The optional enhancements the port supports.
    pub features: &'static [Feature],
}

/// An optional enhancement a port may support. Settings for a feature a game
/// doesn't list are not offered for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    /// Widescreen (and wider) aspect ratios.
    Widescreen,
    /// Frame interpolation above the game's own framerate.
    HighFramerate,
}
