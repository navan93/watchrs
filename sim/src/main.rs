mod hal;

fn main() {
    let mut watch = hal::BrowserWatch::new();
    wasm_bindgen_futures::spawn_local(async move {
        watchrs_app::app_main(&mut watch).await;
    });
}
