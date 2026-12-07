# WatchRs

Rust implementation for the SensorWatch project.

# Getting Started

## Install

### 1. Set up the Rust toolchain
```shell
rustup target add thumbv6m-none-eabi
rustup target add wasm32-unknown-unknown

cargo install wasm-pack
cargo install cargo-binutils

rustup component add llvm-tools-preview
```

## Green Sensor Watch blinky

The firmware BSP in `firmware/src/bsp.rs` targets the green Sensor Watch using
upstream's `OSO-SWAT-A1-05` pin map. It blinks the red backlight on `PA20`;
`PA21` (green) stays off. The blink rate is approximate and uses a busy wait,
so this is a bench test, not battery-life firmware.

From the workspace root, with the upstream `Sensor-Watch/` checkout present:

```sh
cargo firmware
elf=target/thumbv6m-none-eabi/release/watchrs-firmware
rust-objdump -s -j .vector_table "$elf"
rust-objcopy -O binary "$elf" target/watchrs-blinky.bin
python3 Sensor-Watch/utils/uf2conv.py \
    target/watchrs-blinky.bin -b 0x2000 -c -o target/watchrs-blinky.uf2
```

Check that both the vector table and the UF2 start at `0x2000`. Double-tap the
board's reset button, then copy `target/watchrs-blinky.uf2` to the `WATCHBOOT`
drive. After the drive disconnects, look for repeating red flashes separated by
a longer pause; the LCD is not initialized by this firmware.