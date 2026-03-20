use anyhow::Result;
use crate::array_utils::ByteArrayExt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchType {
    Gen1,
    Gen2,
    Gen3,
    MiWatchS3,
    RedmiWatch2,
    RedmiWatch2Lite,
    RedmiWatch3,
    RedmiWatch3Active,
    RedmiWatch4,
    RedmiBandPro,
    MiBand8,
    MiBand9,
    MiBand7Pro,
    MiBand8Pro,
    Undefined,
}

const OFFSET_PREVIEW_V2: usize = 32;
const OFFSET_PREVIEW_V3: usize = 89;
const OFFSET_FACE_ID: usize = 40;

const PREVIEW_SIZES: &[(WatchType, usize, usize)] = &[
    (WatchType::Gen2, 246, 246),
    (WatchType::Gen3, 280, 280),
    (WatchType::MiWatchS3, 326, 326),
    (WatchType::MiWatchS3, 464, 464),
    (WatchType::RedmiWatch2, 178, 178),
    (WatchType::RedmiWatch2Lite, 178, 178),
    (WatchType::RedmiWatch3, 234, 270),
    (WatchType::RedmiWatch3Active, 156, 182),
    (WatchType::RedmiWatch4, 234, 270),
    (WatchType::RedmiWatch4, 390, 450),
    (WatchType::RedmiBandPro, 110, 208),
    (WatchType::MiBand8, 122, 310),
    (WatchType::MiBand9, 122, 310),
    (WatchType::MiBand9, 192, 490),
    (WatchType::MiBand7Pro, 220, 358),
    (WatchType::MiBand8Pro, 230, 328),
    (WatchType::MiBand8Pro, 336, 480),
];

pub fn detect_watch_type(data: &[u8], version: u8) -> Result<WatchType> {
    match version {
        1 => Ok(WatchType::Gen1),
        2 => {
            let preview_offset = data.get_dword(OFFSET_PREVIEW_V2, false) as usize;
            let width = data.get_word(preview_offset + 4, false) as usize;
            let height = data.get_word(preview_offset + 6, false) as usize;
            let face_id = data.get_c_string(OFFSET_FACE_ID);
            let mut t = watchface_from_size(width, height);

            if t == WatchType::RedmiWatch3 && face_id.starts_with("365") {
                t = WatchType::RedmiWatch4;
            }
            if t == WatchType::MiBand8 && face_id.starts_with("366") {
                t = WatchType::MiBand9;
            }
            if face_id.starts_with("1209") {
                t = WatchType::MiBand9;
            }

            Ok(t)
        },
        3 => {
            let preview_offset = data.get_dword(OFFSET_PREVIEW_V3, false) as usize;

            let flag = data.get_byte(preview_offset);
            if flag != 1 {
                anyhow::bail!("Watchface has wrong preview data, version: {}", version);
            }
            let width = data.get_word(preview_offset + 5, false) as usize;
            let height = data.get_word(preview_offset + 7, false) as usize;

            Ok(watchface_from_size(width, height))
        }
        _ => anyhow::bail!("Unsupported watchface version: {}", version),
    }
}

pub fn watchface_from_size(width: usize, height: usize) -> WatchType {
    for (t, w, h) in PREVIEW_SIZES.iter() {
        if *w == width && *h == height {
            return *t;
        }
    }
    WatchType::Undefined
}

pub fn watchface_preview_size(t: WatchType) -> (usize, usize) {
    for (ty, w, h) in PREVIEW_SIZES.iter() {
        if *ty == t {
            return (*w, *h);
        }
    }
    (0, 0)
}
