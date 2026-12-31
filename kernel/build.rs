//! Select the linker script for normal QEMU builds or the rvemu image.

fn main() {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let script = if std::env::var_os("CARGO_FEATURE_RVEMU").is_some() {
        "linker-rvemu.ld"
    } else {
        "linker.ld"
    };
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=linker.ld");
    println!("cargo:rerun-if-changed=linker-rvemu.ld");
    println!("cargo:rustc-link-arg=-T{manifest}/{script}");
}
