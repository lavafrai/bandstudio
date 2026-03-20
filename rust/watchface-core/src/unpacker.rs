use crate::decompiler::*;
use crate::array_utils::ByteArrayExt;
use anyhow::Result;
use crate::watchface::Watchface;
use crate::watch_type::detect_watch_type;

const MAGIC_V1_1: u32 = 1180787557;
const MAGIC_V1_2: u32 = 1181314149;
const MAGIC_V2: u32 = 1520776210;
const MAGIC_V3_1: u32 = 1543;
const MAGIC_V3_2: u32 = 131073;


pub fn unpack(data: &[u8]) -> Result<Watchface> {
    let magic = data.get_dword(0, true);
    let ver = detect_version(data)?;
    println!("Detected watchface version: {}", ver);

    let watchface_type = detect_watch_type(data, ver)?;
    println!("Detected watchface type: {:?}", watchface_type);
    
    let decompiler = get_decompiler(2);
    let watchface = decompiler.decompile(data, watchface_type)?;

    Ok(watchface)
}

fn detect_version(data: &[u8]) -> Result<u8> {
    let magic = data.get_dword(0, true);
    if magic == MAGIC_V1_1 && data.get_dword(4, true) == MAGIC_V1_2 {
        return Ok(1);
    } else if magic == MAGIC_V2 {
        return Ok(2);
    } else if magic == MAGIC_V3_1 && data.get_dword(4, true) == MAGIC_V3_2 {
        return Ok(3);
    }

    anyhow::bail!("Unknown watchface format");
}