use wasm_bindgen::prelude::*;
use watchrs_sim::BrowserWatch;

#[wasm_bindgen]
pub async fn run_simulator(mut watch: BrowserWatch) {
    super::main(&mut watch).await;
}
