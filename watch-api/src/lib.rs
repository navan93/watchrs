//! The watch operations used by the app, provided by each target.

#![no_std]

use core::future::Future;

pub trait Watch {
    /// Turn the backlight on or off using the watch's default color.
    fn set_backlight(&mut self, on: bool);

    /// Wait before the app continues. The browser implementation yields here.
    fn delay_ms(&mut self, ms: u32) -> impl Future<Output = ()>;
}
