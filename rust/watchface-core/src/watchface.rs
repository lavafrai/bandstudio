use derivative::Derivative;
use serde::Serialize;
use std::collections::HashMap;


#[derive(Serialize, Debug, Default)]
pub struct Watchface {
    pub device_type: u32,
    pub title: String,
    pub preview: Option<ImageFile>,
    pub widgets: Vec<WidgetDef>,
    pub images: HashMap<u32, ImageFile>,
    pub image_lists: HashMap<u32, Vec<ImageFile>>,
    pub apps: HashMap<u32, AppData>,
}

#[derive(Serialize, Clone, Derivative)]
#[derivative(Debug)]
pub struct ImageFile {
    pub width: u32,
    pub height: u32,
    // Raw RGBA (4 bytes per pixel) data
    #[derivative(Debug="ignore")]
    #[serde(skip_serializing)]
    pub data: Vec<u8>,
}

#[derive(Serialize, Debug, Clone)]
pub struct AppData {
    pub name: String,
    #[serde(skip_serializing)]
    pub payload: Vec<u8>,
}

#[derive(Serialize, Debug, Clone)]
#[serde(tag = "type")]
pub enum WidgetDef {
    Image { x: i32, y: i32, image_id: u32 },
    DigitalNum { x: i32, y: i32, list_id: u32, alignment: i32, digits: u8, data_src: String },
    ImageList { x: i32, y: i32, list_id: u32, data_src: String },
    AnalogClock {
        hour_x: i32, hour_y: i32, hour_img_id: Option<u32>,
        min_x: i32, min_y: i32, min_img_id: Option<u32>,
        sec_x: i32, sec_y: i32, sec_img_id: Option<u32>,
    },
    CircularGauge { x: i32, y: i32, image_id: u32, data_src: String },
    Button { x: i32, y: i32, action_id: u32, image_name: String, app_name: Option<String> },
    AppContainer { app_name: String },
}
