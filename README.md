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