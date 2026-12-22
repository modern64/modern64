use modern64_data::{GameData, data::GAMES};

pub fn lookup_by_sha1(sha1: &str) -> Option<&'static GameData> {
    GAMES
        .iter()
        .find(|game| game.rom_hashes.iter().any(|h| h.eq_ignore_ascii_case(sha1)))
}

pub fn lookup_by_internal_name(query: &str) -> Option<&'static GameData> {
    GAMES
        .iter()
        .find(|game| game.internal_name.eq_ignore_ascii_case(query))
}
