#![no_std]
#![no_main]

use atsaml22j as _; // Link the device interrupt table.
use cortex_m_rt::entry;
use panic_halt as _;

#[entry]
fn main() -> ! {
    loop {
        cortex_m::asm::nop();
    }
}