#![no_std]
#![no_main]

mod bsp;

use cortex_m::asm;
use cortex_m_rt::entry;
use panic_halt as _;

#[entry]
fn main() -> ! {
    let mut board = bsp::GreenBoard::take().expect("board already initialized");

    // Approximate timing for bring-up: no assumptions about the bootloader's CPU clock.
    loop {
        board.backlight.set_red(true);
        asm::delay(2_000_000);
        board.backlight.set_red(false);
        asm::delay(8_000_000);
    }
}
