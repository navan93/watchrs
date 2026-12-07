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
`wasm-pack` and `cargo-binutils`, and clones the ignored `Sensor-Watch/`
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

- `app/` owns the shared watch `main` and the board and browser startup code.
- `watch-api/` defines the `Watch` API: turn the backlight on or off and wait.
- `firmware/` implements that API with SAM L22 GPIO and approximate CPU delays.
- `sim/` implements that API with the Sensor Watch SVG and a browser timer.

Both builds start from `watchrs-app`. Cargo selects the HAL implementation
for the target, and neither implementation depends on the app. Run
`cargo test-app` to test the shared app with a fake watch.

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
after Rust changes and reload the page. `cargo sim` builds raw Wasm but does
not generate the browser bindings.

## Green Sensor Watch blinky

The firmware BSP in `firmware/src/bsp.rs` targets the green Sensor Watch using
upstream's `OSO-SWAT-A1-05` pin map. It blinks the red backlight on `PA20`;
`PA21` (green) stays off. The blink rate is approximate and uses a busy wait,
so this is a bench test, not battery-life firmware.

From the workspace root, with the upstream `Sensor-Watch/` checkout present:

```sh
make uf2
rust-objdump -s -j .vector_table target/thumbv6m-none-eabi/release/watchrs-app
```

The default output is `target/watchrs-blinky.uf2`. Set `UF2CONV` if your
upstream `uf2conv.py` is in a different location. Check that both the vector
table and the UF2 start at `0x2000`. Double-tap the
board's reset button, then copy `target/watchrs-blinky.uf2` to the `WATCHBOOT`
drive. After the drive disconnects, look for repeating red flashes separated by
a longer pause; the LCD is not initialized by this firmware.