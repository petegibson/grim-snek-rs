//! Firmware build script: for the MCU target, put `memory.x` on the linker
//! search path and pass the cortex-m-rt / defmt linker scripts.
//!
//! It also embeds the build's `git describe --tags --dirty` text as
//! `GRIM_SNEK_BUILD` (host report 0x06), and warns when the latest tag does
//! not match the Cargo version (release: bump `version` in the workspace
//! `Cargo.toml`, commit, `git tag v<version>`).
//!
//! The sensor's power-up register script is not part of the build: the
//! firmware reads it at run time from its own flash page, which the user
//! fills from their own mouse (`just sensor-init`, docs/sensor.md).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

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
    build_version(&manifest, target.starts_with("thumbv"));
}

fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).current_dir(dir).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// `GRIM_SNEK_BUILD` from `git describe`; warnings only for the MCU build,
/// so `just test` does not print them three times.
fn build_version(manifest: &Path, warn: bool) {
    let pkg = env::var("CARGO_PKG_VERSION").unwrap();
    let warning = |msg: String| {
        if warn {
            println!("cargo:warning={msg}");
        }
    };
    // Rebuild when the commit, the tags or the sources (dirty state) change.
    if let Some(dir) = git(manifest, &["rev-parse", "--absolute-git-dir"]) {
        println!("cargo:rerun-if-changed={dir}/HEAD");
    }
    if let Some(common) = git(manifest, &["rev-parse", "--path-format=absolute", "--git-common-dir"]) {
        println!("cargo:rerun-if-changed={common}/refs");
        println!("cargo:rerun-if-changed={common}/packed-refs");
    }
    for p in ["src", "Cargo.toml", "../Cargo.toml", "../Cargo.lock", "../da2-logic/src", "../lpc51u68-hal/src", "../grim-boot/src"] {
        println!("cargo:rerun-if-changed={p}");
    }

    let build = match git(manifest, &["describe", "--tags", "--dirty", "--always"]) {
        Some(d) => d,
        None => {
            warning(format!("not a git checkout: firmware build reported as v{pkg}-unknown"));
            format!("v{pkg}-unknown")
        }
    };
    match git(manifest, &["describe", "--tags", "--abbrev=0"]) {
        Some(tag) if tag.strip_prefix('v').unwrap_or(&tag) == pkg => {}
        Some(tag) => warning(format!(
            "latest git tag {tag} does not match the Cargo version {pkg}: tag the release (git tag v{pkg}) or fix the version"
        )),
        None if build.ends_with("-unknown") => {}
        None => warning(format!("no git tag yet: tag the release with git tag v{pkg}")),
    }
    println!("cargo:rustc-env=GRIM_SNEK_BUILD={build}");
}
