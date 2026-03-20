pub mod watchface;
mod unpacker;
mod array_utils;
pub mod decompiler;
mod watch_type;

use anyhow::{Result};
use crate::unpacker::unpack;
use crate::watchface::Watchface;

pub fn parse_watchface_from_bytes(bytes: &[u8]) -> Result<Watchface> {
    Ok(unpack(bytes)?)
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        let file = "../../test/steins_gate.face.zip";
        let bytes = std::fs::read(file).expect("Failed to read file");
        println!("File size: {} bytes", bytes.len());
        let watchface = super::parse_watchface_from_bytes(&bytes).expect("Failed to parse watchface");
        println!("Parsed watchface: {:?}", watchface);
    }
}
