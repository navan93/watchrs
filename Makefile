.DEFAULT_GOAL := help

CARGO ?= cargo
WASM_BINDGEN ?= wasm-bindgen
PYTHON ?= python3
RUST_OBJCOPY ?= rust-objcopy
UF2CONV ?= Sensor-Watch/utils/uf2conv.py
PORT ?= 8000

# Make rustup shims and cargo-installed tools usable in a fresh macOS shell.
export PATH := $(or $(CARGO_HOME),$(HOME)/.cargo)/bin:/opt/homebrew/opt/rustup/bin:/usr/local/opt/rustup/bin:$(PATH)

TARGET_DIR := $(abspath $(or $(CARGO_TARGET_DIR),target))
override CARGO_TARGET_DIR := $(TARGET_DIR)
export CARGO_TARGET_DIR
FIRMWARE_ELF := $(TARGET_DIR)/thumbv6m-none-eabi/release/watchrs-firmware
FIRMWARE_BIN := $(TARGET_DIR)/watchrs-blinky.bin
FIRMWARE_UF2 := $(TARGET_DIR)/watchrs-blinky.uf2

.PHONY: help dev-check dev-init firmware uf2 sim serve test fmt fmt-check check clean

help:
	@printf '%s\n' \
	  'make dev-check  Check macOS development dependencies without installing' \
	  'make dev-init   Install missing macOS development dependencies' \
	  'make firmware   Build the firmware ELF' \
	  'make uf2        Build and package firmware for WATCHBOOT (does not flash)' \
	  'make sim        Build the browser simulator into sim/pkg/' \
	  'make serve      Build and serve the simulator (PORT=8000 by default)' \
	  'make test       Run workspace tests' \
	  'make fmt        Format Rust code' \
	  'make fmt-check  Check formatting without changing files' \
	  'make check      Check formatting, run tests, and build both targets' \
	  'make clean      Remove Cargo and simulator build artifacts'

dev-check dev-init:
	@CARGO="$(CARGO)" WASM_BINDGEN="$(WASM_BINDGEN)" PYTHON="$(PYTHON)" \
	  RUST_OBJCOPY="$(RUST_OBJCOPY)" UF2CONV="$(UF2CONV)" sh scripts/dev-env.sh $@

firmware:
	$(CARGO) firmware

uf2: firmware
	@test -f "$(UF2CONV)" || { printf '%s\n' 'Missing $(UF2CONV). Add the upstream Sensor-Watch checkout or set UF2CONV.' >&2; exit 1; }
	$(RUST_OBJCOPY) -O binary "$(FIRMWARE_ELF)" "$(FIRMWARE_BIN)"
	$(PYTHON) "$(UF2CONV)" "$(FIRMWARE_BIN)" -b 0x2000 -c -o "$(FIRMWARE_UF2)"

sim:
	$(CARGO) sim
	$(WASM_BINDGEN) --target web --no-typescript --out-dir sim/pkg --out-name watchrs_sim \
	  "$(TARGET_DIR)/wasm32-unknown-unknown/release/watchrs-sim.wasm"

serve: sim
	$(PYTHON) -m http.server "$(PORT)" --bind 127.0.0.1 --directory sim

test:
	$(CARGO) test --workspace

fmt:
	$(CARGO) fmt --all

fmt-check:
	$(CARGO) fmt --all -- --check

check: fmt-check test firmware sim

clean:
	$(CARGO) clean
	$(RM) -r sim/pkg
