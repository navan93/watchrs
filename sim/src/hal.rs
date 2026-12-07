use wasm_bindgen::prelude::*;
use watchrs_watch_api::Watch;

#[wasm_bindgen]
extern "C" {
    pub type BrowserWatch;

    #[wasm_bindgen(method, structural, js_name = setBacklight)]
    fn set_backlight_js(this: &BrowserWatch, on: bool);

    #[wasm_bindgen(method, structural, js_name = delayMs)]
    async fn delay_ms_js(this: &BrowserWatch, ms: u32);
}

impl Watch for BrowserWatch {
    fn set_backlight(&mut self, on: bool) {
        self.set_backlight_js(on);
    }

    async fn delay_ms(&mut self, ms: u32) {
        self.delay_ms_js(ms).await;
    }
}
