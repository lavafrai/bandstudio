pub mod offsets {
    pub const PREVIEW_PTR: usize = 32;
    pub const TITLE_PTR: usize = 104;
    pub const SLOT_COUNT: usize = 28;
    pub const BASE_SLOT_OFFSET: usize = 168;
}

pub mod sections {
    pub const ELEMENTS: usize = 0;
    pub const IMAGES: usize = 2;
    pub const IMAGE_LISTS: usize = 3;
    pub const APPS: usize = 5;
    pub const WIDGETS: usize = 7;
    pub const ACTIONS: usize = 9;
}

pub mod magic {
    pub const COMPRESSED_IMAGE: u32 = 1520771552; // 0x5AA521E0
}

pub mod bpp {
    pub const RGB565: u8 = 2;
    pub const RGB565_ALPHA: u8 = 3;
    pub const RGBA8888: u8 = 4;
}

pub mod target_types {
    pub const IMAGE: u32 = 2;
    pub const APP: u32 = 5;
    pub const WIDGET: u32 = 7;
    pub const ACTION: u32 = 9;
}

pub mod widget_types {
    pub const DIGITAL_NUM: u8 = 1;
    pub const IMAGE_LIST: u8 = 2;
    pub const GAUGE_OR_CLOCK: u8 = 3;
}