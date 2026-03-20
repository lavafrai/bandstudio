use std::collections::HashMap;
use crate::array_utils::ByteArrayExt;
use crate::decompiler::consts::{bpp, offsets, sections, target_types, widget_types};
use crate::decompiler::{image, FaceDecompiler};
use crate::watch_type::WatchType;
use crate::watchface::{AppData, ImageFile, Watchface, WidgetDef};
use anyhow::Result;
use crate::decompiler::image::{extract_image, extract_image_list};
use crate::decompiler::raw::{RawAction, RawElement, RawWidget};
use crate::decompiler::section::SectionIter;

pub struct FaceDecompilerV2;

impl FaceDecompilerV2 {
    pub fn new() -> Self {
        FaceDecompilerV2 {}
    }

    fn read_title(data: &[u8]) -> String {
        if data.get_dword(offsets::TITLE_PTR, false) != u32::MAX {
            return data.get_c_string(offsets::TITLE_PTR);
        }

        let magic_ptr = data.get_dword(116, false) as usize;
        if data.get_byte(111) != 6 || data.get_dword(magic_ptr, false) != 7 {
            return String::new();
        }

        let mut offset = magic_ptr + 20;
        (0..3).map(|i| {
            let len = data.get_dword(magic_ptr + 8 + (i * 4), false) as usize;
            let part = data.get_utf8_string(offset, len).trim().to_string();
            offset += len;
            part
        }).collect::<Vec<_>>().join("|")
    }

    fn parse_elements(data: &[u8], offset: usize, elements: &mut Vec<RawElement>) {
        for (_, _, item) in SectionIter::new(data, offset) {
            elements.push(RawElement {
                target_id: item.get_dword(0, false),
                x: item.get_word(4, false) as i32,
                y: item.get_word(6, false) as i32,
            });
        }
    }

    fn parse_widgets(data: &[u8], offset: usize, widgets: &mut HashMap<u32, RawWidget>) {
        for (id, _, item) in SectionIter::new(data, offset).filter(|(_, _, i)| i.len() >= 12) {
            let word = item.get_word(0, false);
            let force_single = matches!(word, 4361 | 4362 | 4369 | 4370 | 4377 | 4378);

            widgets.insert(id, RawWidget {
                shape: item.get_byte(0),
                data_src: item.get_byte(1),
                digits: if force_single { 1 } else { item.get_byte(2) },
                align: item.get_byte(3) & 3,
                type_id: item.get_byte(3) >> 4,
                target_id: item.get_dword(8, false),
                x: if item.len() >= 32 { item.get_word(20, false) as i32 } else { 0 },
                y: if item.len() >= 32 { item.get_word(22, false) as i32 } else { 0 },
            });
        }
    }

    fn parse_actions(data: &[u8], offset: usize, actions: &mut HashMap<u32, RawAction>) {
        for (id, _, item) in SectionIter::new(data, offset).filter(|(_, _, i)| i.len() >= 48) {
            let img_num = item.get_dword(32, false) & 0xFF;
            if img_num != 0 {
                actions.insert(id, RawAction {
                    image_name: format!("img_{:04}.png", img_num),
                    action_id: item.get_dword(40, false),
                    app_id: item.get_dword(44, false),
                });
            }
        }
    }

    fn parse_apps(data: &[u8], offset: usize, wf: &mut Watchface) {
        for (id, ptr, item) in SectionIter::new(data, offset) {
            let payload_len = (item.get_dword(0, false) & 0xFFFFFF) as usize;
            let name_len = item.get_byte(3) as usize;

            let full_data = data.get_slice(ptr, 20 + name_len + payload_len);
            if full_data.len() >= 20 + name_len {
                wf.apps.insert(id, AppData {
                    name: full_data.get_utf8_string(20, name_len),
                    payload: full_data[20 + name_len..].to_vec(),
                });
            }
        }
    }

    fn parse_images(data: &[u8], offset: usize, watch_type: WatchType, wf: &mut Watchface) {
        for (id, _, item) in SectionIter::new(data, offset) {
            if let Some(img) = extract_image(item, watch_type) {
                wf.images.insert(id, img);
            }
        }
    }

    fn parse_image_lists(data: &[u8], offset: usize, watch_type: WatchType, wf: &mut Watchface) {
        for (id, _, list_data) in SectionIter::new(data, offset) {
            if let Some(images) = extract_image_list(list_data, watch_type) {
                wf.image_lists.insert(id, images);
            }
        }
    }

    fn build_composition(wf: &mut Watchface, elements: &[RawElement], widgets: &HashMap<u32, RawWidget>, actions: &HashMap<u32, RawAction>) {
        for e in elements {
            let target_type = e.target_id >> 24;

            match target_type {
                target_types::IMAGE => wf.widgets.push(WidgetDef::Image { x: e.x, y: e.y, image_id: e.target_id }),
                target_types::APP => {
                    if let Some(app) = wf.apps.get(&e.target_id) {
                        wf.widgets.push(WidgetDef::AppContainer { app_name: app.name.clone() });
                    }
                },
                target_types::ACTION => {
                    if let Some(act) = actions.get(&e.target_id) {
                        let app_name = (act.action_id == 594678784).then(|| wf.apps.get(&act.app_id).map(|a| a.name.clone())).flatten();
                        wf.widgets.push(WidgetDef::Button { x: e.x, y: e.y, action_id: act.action_id, image_name: act.image_name.clone(), app_name });
                    }
                },
                target_types::WIDGET => {
                    if let Some(wdgt) = widgets.get(&e.target_id) {
                        Self::compose_widget(wf, e, wdgt);
                    }
                },
                _ => {}
            }
        }
    }

    fn compose_widget(wf: &mut Watchface, e: &RawElement, w: &RawWidget) {
        let data_src = format!("{:02X}{:02X}", w.shape, w.data_src);

        match w.type_id {
            widget_types::DIGITAL_NUM => wf.widgets.push(WidgetDef::DigitalNum {
                x: e.x, y: e.y, list_id: w.target_id, data_src, digits: w.digits, alignment: match w.align { 1 => 2, 2 => 1, _ => 0 }
            }),
            widget_types::IMAGE_LIST => wf.widgets.push(WidgetDef::ImageList {
                x: e.x, y: e.y, list_id: w.target_id, data_src
            }),
            widget_types::GAUGE_OR_CLOCK => {
                if w.data_src == 17 {
                    Self::update_analog_clock(wf, w);
                } else {
                    wf.widgets.push(WidgetDef::CircularGauge { x: e.x, y: e.y, image_id: w.target_id, data_src });
                }
            },
            _ => {}
        }
    }

    fn update_analog_clock(wf: &mut Watchface, w: &RawWidget) {
        let pos = wf.widgets.iter().position(|wdgt| matches!(wdgt, WidgetDef::AnalogClock { .. }));
        let idx = pos.unwrap_or_else(|| {
            wf.widgets.push(WidgetDef::AnalogClock { hour_x: 0, hour_y: 0, hour_img_id: None, min_x: 0, min_y: 0, min_img_id: None, sec_x: 0, sec_y: 0, sec_img_id: None });
            wf.widgets.len() - 1
        });

        if let WidgetDef::AnalogClock { hour_x, hour_y, hour_img_id, min_x, min_y, min_img_id, sec_x, sec_y, sec_img_id } = &mut wf.widgets[idx] {
            match w.shape {
                8  => { *hour_img_id = Some(w.target_id); *hour_x = w.x; *hour_y = w.y; },
                16 => { *min_img_id = Some(w.target_id); *min_x = w.x; *min_y = w.y; },
                24 => { *sec_img_id = Some(w.target_id); *sec_x = w.x; *sec_y = w.y; },
                _ => {}
            }
        }
    }
}

impl FaceDecompiler for FaceDecompilerV2 {
    fn decompile(&self, data: &[u8], watch_type: WatchType) -> Result<Watchface> {
        let mut wf = Watchface::default();
        wf.device_type = watch_type as u32;
        wf.title = Self::read_title(data);

        let preview_ptr = data.get_dword(offsets::PREVIEW_PTR, false) as usize;
        let preview_size = data.get_dword(preview_ptr + 8, false) as usize;
        wf.preview = extract_image(data.get_slice(preview_ptr, preview_size + 12), watch_type);

        if data.get_byte(offsets::SLOT_COUNT) > 0 {
            let mut offset = offsets::BASE_SLOT_OFFSET
                + (data.get_byte(29) as usize * 4)
                + (data.get_byte(24) as usize * 4)
                + 8; // Сразу пропускаем заголовок слота

            let mut elements = Vec::new();
            let mut widgets = HashMap::new();
            let mut actions = HashMap::new();

            for i in 0..10 {
                match i {
                    sections::ELEMENTS => Self::parse_elements(data, offset, &mut elements),
                    sections::IMAGES => Self::parse_images(data, offset, watch_type, &mut wf),
                    sections::IMAGE_LISTS => Self::parse_image_lists(data, offset, watch_type, &mut wf),
                    sections::APPS => Self::parse_apps(data, offset, &mut wf),
                    sections::WIDGETS => Self::parse_widgets(data, offset, &mut widgets),
                    sections::ACTIONS => Self::parse_actions(data, offset, &mut actions),
                    _ => {}
                }
                offset += 8;
            }

            // Фикс для новых часов: фейковый нулевой элемент
            if matches!(watch_type, WatchType::MiWatchS3 | WatchType::RedmiWatch4 | WatchType::MiBand9 /* | Gen3 */) {
                elements.insert(0, RawElement { target_id: 0, x: 0, y: 0 });
            }

            Self::build_composition(&mut wf, &elements, &widgets, &actions);
        }

        Ok(wf)
    }
}