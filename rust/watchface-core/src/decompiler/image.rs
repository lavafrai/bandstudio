use crate::array_utils::ByteArrayExt;
use crate::decompiler::image;
use crate::watch_type::WatchType;
use crate::watchface::ImageFile;
use super::consts::{magic, bpp};

pub fn extract_image(raw_struct: &[u8], watch_type: WatchType) -> Option<ImageFile> {
    if raw_struct.len() < 16 { return None; }

    let width = raw_struct.get_word(4, false) as u32;
    let height = raw_struct.get_word(6, false) as u32;
    let magic_number = raw_struct.get_dword(12, false);

    let rgba_pixels = if magic_number == magic::COMPRESSED_IMAGE {
        let header_val = raw_struct.get_dword(16, false);
        let bytes_per_pixel = (header_val & 0x0F) as u8;
        let uncompressed_len = (header_val >> 4) as usize;

        let compressed_data = raw_struct.get_slice(20, raw_struct.len() - 20);

        let decompressed = decode_rle_v10(compressed_data, uncompressed_len, bytes_per_pixel);

        raw_to_rgba(&decompressed, width, height, bytes_per_pixel)
    } else {
        let mut pixel_format = raw_struct.get_byte(1);
        if raw_struct.get_dword(0, false) == 0 { pixel_format = bpp::RGBA8888; }

        let raw_pixels = raw_struct.get_slice(12, raw_struct.len() - 12);
        raw_to_rgba(raw_pixels, width, height, pixel_format)
    };

    Some(ImageFile { width, height, data: rgba_pixels })
}

pub fn extract_image_list(list_data: &[u8], watch_type: WatchType) -> Option<Vec<ImageFile>> {
    if list_data.len() < 12 { return None; }

    let width = list_data.get_word(4, false) as u32;
    let height = list_data.get_word(6, false) as u32;
    let image_count = list_data.get_byte(1) as usize;

    if width == 0 || height == 0 || image_count == 0 {
        return None;
    }

    let rle_type = list_data.get_byte(0);
    let mut pixel_format = list_data.get_byte(2);

    if rle_type == 0 && pixel_format == 0 { pixel_format = bpp::RGBA8888; }
    if matches!(watch_type, WatchType::MiBand9) && rle_type == 16 {
        pixel_format = bpp::RGB565_ALPHA;
    }

    let bytes_per_pixel = match pixel_format {
        bpp::RGB565 => 2,
        bpp::RGB565_ALPHA => 3,
        bpp::RGBA8888 => 4,
        _ => return None,
    };
    let single_image_size = (width * height) as usize * bytes_per_pixel;

    let pixel_data_block = list_data.get_slice(12, list_data.len() - 12);

    let mut result_images = Vec::with_capacity(image_count);

    for i in 0..image_count {
        let start = i * single_image_size;
        let end = start + single_image_size;

        if end > pixel_data_block.len() {
            break;
        }

        let image_pixel_data = &pixel_data_block[start..end];

        let rgba_data = image::raw_to_rgba(image_pixel_data, width, height, pixel_format);

        result_images.push(ImageFile {
            width,
            height,
            data: rgba_data,
        });
    }

    Some(result_images)
}

fn raw_to_rgba(data: &[u8], width: u32, height: u32, bpp: u8) -> Vec<u8> {
    let total_pixels = (width * height) as usize;
    let mut rgba = Vec::with_capacity(total_pixels * 4);

    match bpp {
        bpp::RGBA8888 => {
            let len = std::cmp::min(data.len(), total_pixels * 4);
            rgba.extend_from_slice(&data[..len]);
        },
        bpp::RGB565 => {
            for chunk in data.chunks_exact(2).take(total_pixels) {
                let rgb = u16::from_le_bytes([chunk[0], chunk[1]]);
                let r = ((rgb >> 11) & 0x1F) as u8;
                let g = ((rgb >> 5) & 0x3F) as u8;
                let b = (rgb & 0x1F) as u8;

                rgba.extend_from_slice(&[
                    (r << 3) | (r >> 2),
                    (g << 2) | (g >> 4),
                    (b << 3) | (b >> 2),
                    255
                ]);
            }
        },
        bpp::RGB565_ALPHA => {
            for chunk in data.chunks_exact(3).take(total_pixels) {
                let rgb = u16::from_le_bytes([chunk[0], chunk[1]]);
                let r = ((rgb >> 11) & 0x1F) as u8;
                let g = ((rgb >> 5) & 0x3F) as u8;
                let b = (rgb & 0x1F) as u8;

                rgba.extend_from_slice(&[
                    (r << 3) | (r >> 2),
                    (g << 2) | (g >> 4),
                    (b << 3) | (b >> 2),
                    chunk[2]
                ]);
            }
        },
        _ => {}
    }

    rgba.resize(total_pixels * 4, 0);
    rgba
}

fn decode_rle_v10(compressed: &[u8], uncompressed_len: usize, bpp: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity(uncompressed_len);
    let mut i = 0;
    let bpp = bpp as usize;

    while i < compressed.len() && out.len() < uncompressed_len {
        let header = compressed[i];
        i += 1;

        let count = (header & 0x7F) as usize;

        if count == 0 || i + bpp > compressed.len() {
            break;
        }

        let pixel = &compressed[i .. i + bpp];
        i += bpp;

        for _ in 0..count {
            out.extend_from_slice(pixel);
            if out.len() >= uncompressed_len {
                break;
            }
        }
    }

    out.resize(uncompressed_len, 0);
    out
}