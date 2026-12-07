# WatchRs

Rust implementation for the SensorWatch project.

# Getting Started

## macOS development setup

Install Xcode Command Line Tools (`xcode-select --install`) and finish the
installer before running Make. If Rustup or Python 3 is missing, install
[Homebrew](https://brew.sh/) and put it on your `PATH`.

```sh
make dev-check  # Report missing tools without installing anything
make dev-init   # Set up missing dependencies and recheck
```

Setup uses your active Rustup toolchain, or installs stable if there isn't one.
It adds the ARM and Wasm targets, Rustfmt and LLVM tools, installs missing
`wasm-bindgen-cli` (matching `Cargo.lock`) and `cargo-binutils`, and clones the ignored `Sensor-Watch/`
checkout if needed for UF2 packaging. Existing checkouts are left intact.
If you installed Homebrew outside its standard macOS prefix and use its
Rustup, add `$(brew --prefix rustup)/bin` to your shell's `PATH`.

## Common commands

Run `make` (or `make help`) from the workspace root to list the available targets.

| Command | What it does |
| --- | --- |
| `make dev-check` | Check local macOS toolchain and packaging prerequisites. |
| `make dev-init` | Set up missing macOS development dependencies. |
| `make firmware` | Build the watch firmware ELF. |
| `make uf2` | Build and package the firmware for WATCHBOOT without flashing it. |
| `make sim` | Build the browser simulator into `sim/pkg/`. |
| `make serve` | Build and serve the simulator on localhost. Override the port with `make serve PORT=8080`. |
| `make test` | Run the workspace tests. |
| `make fmt` / `make fmt-check` | Format Rust code or check formatting. |
| `make check` | Check formatting, run tests, and build both targets. |
| `make clean` | Remove Cargo and simulator build artifacts. |

## Project layout

- `app/` is a target-agnostic `no_std` library with the shared async blinky loop.
- `watch-api/` defines `Watch` for backlight and delays.
- `firmware/src/main.rs` initializes the SAM L22 peripherals and drives the app.
- `sim/src/main.rs` initializes the SVG backlight and runs the app with browser timers.

Both executables depend on `app/`; `app/` depends only on `watch-api/`. Each
entry point initializes its own watch, then hands it to `watchrs_app::app_main`.

## Browser simulator

From the workspace root:

```sh
make serve
```

Open [http://127.0.0.1:8000](http://127.0.0.1:8000/) to see the red backlight
flash. Both upstream watch skins are available; the LCD stays blank and the
buttons do nothing.

The simulator compiles Rust directly to WebAssembly with wasm-bindgen; it
doesn't need Emscripten or a local `Sensor-Watch/` checkout. Run `make sim`
after Rust changes and reload the page. `cargo sim` enables the simulator's
`browser` feature and builds for `wasm32-unknown-unknown`; `make sim` also
generates the browser bindings that start its `main`.

## Green Sensor Watch blinky

The firmware BSP in `firmware/src/bsp.rs` targets the green Sensor Watch using
upstream's `OSO-SWAT-A1-05` pin map. It blinks the red backlight on `PA20`;
`PA21` (green) stays off. The blink rate is approximate and uses a busy wait,
so this is a bench test, not battery-life firmware.

`make firmware` enables the firmware binary's `board` feature and builds it
for `thumbv6m-none-eabi`. Host and browser workspace checks skip this binary.

From the workspace root, with the upstream `Sensor-Watch/` checkout present:

```sh
make uf2
rust-objdump -s -j .vector_table target/thumbv6m-none-eabi/release/watchrs-firmware
```

The default output is `target/watchrs-blinky.uf2`. Set `UF2CONV` if your
upstream `uf2conv.py` is in a different location. Check that both the vector
table and the UF2 start at `0x2000`. Double-tap the
board's reset button, then copy `target/watchrs-blinky.uf2` to the `WATCHBOOT`
drive. After the drive disconnects, look for repeating red flashes separated by
a longer pause; the LCD is not initialized by this firmware.