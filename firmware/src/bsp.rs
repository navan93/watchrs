//! Board support for the green Sensor Watch (OSO-SWAT-A1-05 pin map).

use atsaml22j::{Peripherals, Port};
use cortex_m::asm;
use watchrs_watch_api::Watch;

// Sensor-Watch/boards/OSO-SWAT-A1-05/pins.h, non-blue variant.
const PORT_A: usize = 0;
const RED_PIN: usize = 20;
const GREEN_PIN: usize = 21;
const RED_MASK: u32 = 1 << RED_PIN;
const BACKLIGHT_MASK: u32 = RED_MASK | (1 << GREEN_PIN);

pub struct GreenBoard {
    port: Port,
}

impl GreenBoard {
    /// Claim the board's peripherals and prepare the backlight.
    pub fn take() -> Option<Self> {
        let device = Peripherals::take()?;
        // Only enable the PORT clock; preserve the other peripheral clocks.
        device.mclk.apbbmask().modify(|_, w| w.port_().set_bit());
        let port = device.port;
        // Both LED channels are active high. Preload off, then take the pins
        // back from any peripheral mux left in place by the bootloader.
        // SAFETY: The masks select only the two backlight pins owned by this BSP.
        port.outclr(PORT_A)
            .write(|w| unsafe { w.bits(BACKLIGHT_MASK) });
        port.pincfg0_(RED_PIN).reset();
        port.pincfg0_(GREEN_PIN).reset();
        port.dirset(PORT_A)
            .write(|w| unsafe { w.bits(BACKLIGHT_MASK) });
        Some(Self { port })
    }
}

impl Watch for GreenBoard {
    fn set_backlight(&mut self, on: bool) {
        // SAFETY: The mask selects only the red backlight output.
        if on {
            self.port
                .outset(PORT_A)
                .write(|w| unsafe { w.bits(RED_MASK) });
        } else {
            self.port
                .outclr(PORT_A)
                .write(|w| unsafe { w.bits(RED_MASK) });
        }
    }

    async fn delay_ms(&mut self, ms: u32) {
        // Uncalibrated bring-up timing: keep the original delay cycle counts.
        const CYCLES_PER_MS: u32 = 10_000;
        asm::delay(ms.saturating_mul(CYCLES_PER_MS));
    }
}
