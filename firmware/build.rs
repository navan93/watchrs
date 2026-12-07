fn main() {
    // Cargo reads `cargo:` lines on stdout as build instructions.

    // Rerun this build script when the memory layout changes.
    println!("cargo:rerun-if-changed=memory.x");

    // Add the firmware directory to the linker's search path so link.x can find memory.x.
    println!("cargo:rustc-link-search={}", env!("CARGO_MANIFEST_DIR"));
}
