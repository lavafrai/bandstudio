use anyhow::Result;
use crate::decompiler::v2::FaceDecompilerV2;
use crate::watch_type::WatchType;
use crate::watchface::Watchface;

pub trait FaceDecompiler {
    fn decompile(&self, data: &[u8], watch_type: WatchType) -> Result<Watchface>;
    
}

pub fn get_decompiler(version: u8) -> Box<dyn FaceDecompiler> {
    match version {
        // 1 => Box::new(FaceDecompilerV1 {}),
        2 => Box::new(FaceDecompilerV2::new()),
        // 3 => Box::new(FaceDecompilerV3 {}),
        _ => panic!("Unsupported watchface version"),
    }
}
