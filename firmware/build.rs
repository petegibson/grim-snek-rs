//! Firmware build script: for the MCU target, put `memory.x` on the linker
//! search path and pass the cortex-m-rt / defmt linker scripts.
//!
//! The sensor's power-up register script is not part of the build: the
//! firmware reads it at run time from its own flash page, which the user
//! fills from their own mouse (`just sensor-init`, docs/sensor.md).

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let target = env::var("TARGET").unwrap_or_default();

    if target.starts_with("thumbv") {
        fs::copy(manifest.join("memory.x"), out.join("memory.x")).unwrap();
        println!("cargo:rustc-link-search={}", out.display());
        println!("cargo:rustc-link-arg-bins=--nmagic");
        println!("cargo:rustc-link-arg-bins=-Tlink.x");
        println!("cargo:rustc-link-arg-bins=-Tdefmt.x");
    }
    println!("cargo:rerun-if-changed=memory.x");
    println!("cargo:rerun-if-changed=build.rs");
}
