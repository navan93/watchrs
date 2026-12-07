//! Board support for the green Sensor Watch (OSO-SWAT-A1-05 pin map).

use atsaml22j::{Peripherals, Port};

// Sensor-Watch/boards/OSO-SWAT-A1-05/pins.h, non-blue variant.
const PORT_A: usize = 0;
const RED_PIN: usize = 20;
const GREEN_PIN: usize = 21;
const RED_MASK: u32 = 1 << RED_PIN;
const BACKLIGHT_MASK: u32 = RED_MASK | (1 << GREEN_PIN);

pub struct GreenBoard {
    pub backlight: Backlight,
}

impl GreenBoard {
    pub fn take() -> Option<Self> {
        let device = Peripherals::take()?;
        // Only enable the PORT clock; preserve the other peripheral clocks.
        device.mclk.apbbmask().modify(|_, w| w.port_().set_bit());
        Some(Self {
            backlight: Backlight::new(device.port),
        })
    }
}

pub struct Backlight {
    port: Port,
}

impl Backlight {
    fn new(port: Port) -> Self {
        // Both LED channels are active high. Preload off, then take the pins
        // back from any peripheral mux left in place by the bootloader.
        // SAFETY: The masks select only the two backlight pins owned by this BSP.
        port.outclr(PORT_A)
            .write(|w| unsafe { w.bits(BACKLIGHT_MASK) });
        port.pincfg0_(RED_PIN).reset();
        port.pincfg0_(GREEN_PIN).reset();
        port.dirset(PORT_A)
            .write(|w| unsafe { w.bits(BACKLIGHT_MASK) });
        Self { port }
    }

    pub fn set_red(&mut self, on: bool) {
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
}
