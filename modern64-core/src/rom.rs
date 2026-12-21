use sha1::{Digest, Sha1};

pub fn hash_rom(rom_data: Vec<u8>) -> String {
    let rom_sha1 = Sha1::digest(&rom_data);
    let rom_sha1_hex: String = rom_sha1.iter().map(|b| format!("{b:02x}")).collect();

    rom_sha1_hex
}
