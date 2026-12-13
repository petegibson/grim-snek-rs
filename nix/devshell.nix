# Dev shell with every tool the justfile and docs use; shared by flake.nix
# (`nix develop`) and shell.nix (`nix-shell`). Optional: `just` works with
# the same tools installed any other way (docs/BUILD.md).
{ pkgs }:
pkgs.mkShell {
  packages =
    with pkgs;
    [
      # Installs the toolchain pinned in rust-toolchain.toml
      # (1.96.0 + thumbv6m-none-eabi) on first use.
      rustup
      just
      # stdenv already provides the host C linker (`cc`) for build scripts
      # and host tests.
      python3 # tools/da2ctl.py, tools/extract
      dfu-util # just flash-app
      probe-rs-tools # defmt logs over SWD (optional)
    ]
    ++ lib.optionals stdenv.hostPlatform.isLinux [
      # just backup / install-bootloader (NXP ROM USB drive)
      udisks
      util-linux
    ];

  shellHook = ''
    echo "grim-snek dev shell: just --list"
  '';
}
