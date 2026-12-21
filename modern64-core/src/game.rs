use modern64_data::GameData;

#[derive(Debug)]
pub struct Game {
    pub name: String,
    pub rom_hashes: Vec<String>,
    pub repo: String,
}

impl From<&GameData> for Game {
    fn from(data: &GameData) -> Self {
        Self {
            name: data.name.to_owned(),
            rom_hashes: data.rom_hashes.iter().map(|&h| h.to_owned()).collect(),
            repo: data.repo.to_owned(),
        }
    }
}
