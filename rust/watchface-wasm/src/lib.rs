use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::*;
use wasm_bindgen::prelude::wasm_bindgen;
use watchface_core::watchface::Watchface;

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub struct WatchfaceHandle {
    inner: Watchface,
}

#[wasm_bindgen]
pub fn parse_watchface_wasm(input: &[u8]) -> Result<WatchfaceHandle, JsValue> {
    match watchface_core::parse_watchface_from_bytes(input) {
        Ok(wf) => Ok(WatchfaceHandle { inner: wf }),
        Err(e) => Err(JsValue::from_str(&format!("parse error: {}", e))),
    }
}

#[wasm_bindgen]
impl WatchfaceHandle {
    #[wasm_bindgen(js_name = getManifest)]
    pub fn get_manifest(&self) -> Result<JsValue, JsValue> {
        serde_wasm_bindgen::to_value(&self.inner)
            .map_err(|e| JsValue::from_str(&format!("serialize error: {}", e)))
    }

    #[wasm_bindgen(js_name = getImageData)]
    pub fn get_image_data(&self, id: u32) -> Option<Vec<u8>> {
        self.inner.images.get(&id).map(|img| img.data.clone())
    }

    #[wasm_bindgen(js_name = getImageInfo)]
    pub fn get_image_info(&self, id: u32) -> JsValue {
        if let Some(img) = self.inner.images.get(&id) {
            let info = js_sys::Object::new();
            js_sys::Reflect::set(&info, &"width".into(), &img.width.into()).unwrap();
            js_sys::Reflect::set(&info, &"height".into(), &img.height.into()).unwrap();
            info.into()
        } else {
            JsValue::NULL
        }
    }

    #[wasm_bindgen(js_name = getImageListData)]
    pub fn get_image_list_data(&self, list_id: u32, index: usize) -> Option<Vec<u8>> {
        self.inner.image_lists.get(&list_id)
            .and_then(|list| list.get(index))
            .map(|img| img.data.clone())
    }
}
