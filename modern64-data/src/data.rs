use crate::{Feature, GameData};

pub const GAMES: &[GameData] = &[
    GameData {
        internal_name: "sm64",
        name: "Super Mario 64",
        rom_hashes: &[
            // Japan
            "8a20a5c83d6ceb0f0506cfc9fa20d8f438cafe51",
            // US
            "9bef1128717f958171a4afac3ed78ee2bb4e86ce",
            // EU
            "4ac5721683d0e0b6bbb561b58a71740845dceea9",
        ],
        repo: "https://github.com/modern64/sm64",
        features: &[Feature::Widescreen, Feature::HighFramerate],
    },
    GameData {
        internal_name: "oot",
        name: "The Legend of Zelda: Ocarina of Time",
        rom_hashes: &[
            // Japan
            "c892bbda3993e66bd0d56a10ecd30b1ee612210f",
            "dbfc81f655187dc6fefd93fa6798face770d579d",
            "fa5f5942b27480d60243c2d52c0e93e26b9e6b86",
            // US
            "ad69c91157f6705e8ab06c79fe08aad47bb57ba7",
            "d3ecb253776cd847a5aa63d859d8c89a2f37b364",
            "41b3bdc48d98c48529219919015a1af22f5057c2",
            // EU
            "cfbb98d392e4a9d39da8285d10cbef3974c2f012",
            "328a1f1beba30ce5e178f031662019eb32c5f3b5",
        ],
        repo: "https://github.com/modern64/oot",
        features: &[Feature::Widescreen, Feature::HighFramerate],
    },
];
