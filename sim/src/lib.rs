#![cfg(all(target_arch = "wasm32", target_os = "unknown"))]

mod hal;

pub use hal::BrowserWatch;
