pub mod data;

#[derive(Debug)]
pub struct GameData {
    pub internal_name: &'static str,
    pub name: &'static str,
    pub rom_hashes: &'static [&'static str],
    pub repo: &'static str,
}
