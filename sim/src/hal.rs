use wasm_bindgen::prelude::*;
use watchrs_watch_api::Watch;

#[wasm_bindgen]
extern "C" {
    pub type BrowserHal;

    #[wasm_bindgen(method, structural, js_name = setBacklight)]
    fn set_backlight_js(this: &BrowserHal, on: bool);

    #[wasm_bindgen(method, structural, js_name = delayMs)]
    async fn delay_ms_js(this: &BrowserHal, ms: u32);
}

#[wasm_bindgen(module = "/hal.js")]
extern "C" {
    #[wasm_bindgen(js_name = initWatch)]
    fn init_watch() -> BrowserHal;
}

pub struct BrowserWatch(BrowserHal);

impl BrowserWatch {
    pub fn new() -> Self {
        Self(init_watch())
    }
}

impl Watch for BrowserWatch {
    fn set_backlight(&mut self, on: bool) {
        self.0.set_backlight_js(on);
    }

    async fn delay_ms(&mut self, ms: u32) {
        self.0.delay_ms_js(ms).await;
    }
}
