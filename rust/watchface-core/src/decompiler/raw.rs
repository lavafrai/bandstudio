#[derive(Debug)]
pub struct RawElement {
    pub target_id: u32,
    pub x: i32,
    pub y: i32
}

#[derive(Debug)]
pub struct RawWidget {
    pub shape: u8,
    pub data_src: u8,
    pub x: i32,
    pub y: i32,
    pub align: u8,
    pub digits: u8,
    pub type_id: u8,
    pub target_id: u32
}

#[derive(Debug)]
pub struct RawAction {
    pub image_name: String,
    pub action_id: u32,
    pub app_id: u32
}