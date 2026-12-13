include!("../grim-boot/build_version.rs");

fn main() {
    // The firmware build prints the tag warnings; one copy is enough.
    build_version(Path::new(env!("CARGO_MANIFEST_DIR")), false);
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=memory.x");
    println!("cargo:rustc-link-search={}", env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-arg=--nmagic");
    println!("cargo:rustc-link-arg=-Tlink.x");
}
