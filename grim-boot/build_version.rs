// Shared by the firmware and bootloader build scripts (`include!`d):
// `GRIM_SNEK_BUILD` from `git describe --tags --dirty`, and a warning when
// the latest tag does not match the Cargo version.

use std::env;
use std::path::Path;
use std::process::Command;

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
    for p in ["src", "Cargo.toml", "../Cargo.toml", "../Cargo.lock", "../da2-logic/src", "../lpc51u68-hal/src", "../grim-boot/src", "../bootloader/src", "../firmware/src"] {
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
