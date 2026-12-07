#!/bin/sh
set -eu

: "${CARGO:=cargo}" "${WASM_BINDGEN:=wasm-bindgen}" "${PYTHON:=python3}"
: "${RUST_OBJCOPY:=rust-objcopy}" "${UF2CONV:=Sensor-Watch/utils/uf2conv.py}"

fail() { printf '%s\n' "$*" >&2; exit 1; }

[ "$(uname -s)" = Darwin ] || fail 'This development setup is for macOS.'

apple_tools_ready() {
    xcode-select -p && xcrun --find clang
}

python_ready() {
    "$PYTHON" -c 'import http.server, sys; sys.exit(sys.version_info < (3, 7))'
}

target_ready() {
    rustup target list --installed | grep -Fx "$1"
}

component_ready() {
    rustup component list --installed | grep -Eq "^$1(-|$)"
}

# The CLI and the Rust crate must use the same wasm-bindgen schema version.
bindgen_version=$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/"/, "", $3); print $3; exit }' Cargo.lock)
bindgen_ready() {
    [ "$("$WASM_BINDGEN" --version)" = "wasm-bindgen $bindgen_version" ]
}

check() {
    label=$1
    hint=$2
    shift 2
    if "$@" >/dev/null 2>&1; then
        printf '  OK       %s\n' "$label"
    else
        printf '  MISSING  %s — %s\n' "$label" "$hint"
        missing=1
    fi
}

check_env() {
    missing=0
    check 'Xcode Command Line Tools' 'run xcode-select --install' apple_tools_ready
    check 'Git' 'install Xcode Command Line Tools' git --version
    check 'Python 3.7+' 'brew install python or set PYTHON' python_ready
    check 'Rustup' 'run make dev-init' rustup --version
    check 'Cargo' 'run make dev-init' "$CARGO" --version
    if command -v rustup >/dev/null 2>&1; then
        check 'Active Rust toolchain' 'run make dev-init' rustup show active-toolchain
        check 'Rust target thumbv6m-none-eabi' 'run make dev-init' target_ready thumbv6m-none-eabi
        check 'Rust target wasm32-unknown-unknown' 'run make dev-init' target_ready wasm32-unknown-unknown
        check 'Rustfmt' 'run make dev-init' component_ready rustfmt
        check 'LLVM tools' 'run make dev-init' component_ready llvm-tools
    fi
    check "wasm-bindgen $bindgen_version" 'run make dev-init' bindgen_ready
    check 'rust-objcopy' 'run make dev-init' "$RUST_OBJCOPY" --version
    check 'rust-objdump' 'run make dev-init' rust-objdump --version
    check 'Sensor Watch UF2 converter' 'run make dev-init or set UF2CONV' test -r "$UF2CONV"
    return "$missing"
}

brew_install() {
    command -v brew >/dev/null 2>&1 || fail 'Install Homebrew from https://brew.sh and add it to PATH, then rerun make dev-init.'
    brew install "$@"
}

init_env() {
    apple_tools_ready >/dev/null 2>&1 || fail 'Run xcode-select --install, finish the installer, then rerun make dev-init.'
    git --version >/dev/null 2>&1 || fail 'Git is unavailable. Check your Xcode Command Line Tools installation.'
    if ! python_ready >/dev/null 2>&1; then
        [ "$PYTHON" = python3 ] || fail "Configured Python is unavailable or too old: $PYTHON"
        brew_install python
    fi
    if ! command -v rustup >/dev/null 2>&1; then
        brew_install rustup
        rustup_prefix=$(brew --prefix rustup)
        PATH="$rustup_prefix/bin:$PATH"
        export PATH
    fi
    if ! rustup show active-toolchain >/dev/null 2>&1; then
        rustup toolchain install stable --profile minimal
        rustup default stable
    fi
    rustup target add thumbv6m-none-eabi wasm32-unknown-unknown
    rustup component add llvm-tools-preview rustfmt
    if ! bindgen_ready 2>/dev/null; then
        [ "$WASM_BINDGEN" = wasm-bindgen ] || fail "Configured WASM_BINDGEN must be version $bindgen_version: $WASM_BINDGEN"
        "$CARGO" install --locked wasm-bindgen-cli --version "$bindgen_version"
    fi
    if ! "$RUST_OBJCOPY" --version >/dev/null 2>&1 || ! rust-objdump --version >/dev/null 2>&1; then
        [ "$RUST_OBJCOPY" = rust-objcopy ] || fail "Check configured RUST_OBJCOPY and rust-objdump: $RUST_OBJCOPY"
        "$CARGO" install --locked cargo-binutils
    fi
    if [ ! -r "$UF2CONV" ] && [ "$UF2CONV" = Sensor-Watch/utils/uf2conv.py ] && [ ! -e Sensor-Watch ] && [ ! -L Sensor-Watch ]; then
        git clone --depth 1 https://github.com/joeycastillo/Sensor-Watch.git Sensor-Watch
    fi
    check_env
}

case "${1:-}" in
    dev-check) check_env ;;
    dev-init) init_env ;;
    *) fail 'Usage: make dev-check or make dev-init' ;;
esac
