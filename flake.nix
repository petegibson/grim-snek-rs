{
  description = "Grim Snek: open firmware for the Razer DeathAdder V2";

  # Optional dev shell with every tool the justfile and docs use. Nothing
  # requires it; `just` works with the same tools installed any other way
  # (docs/BUILD.md).
  #
  #   nix develop        # then: just build / just test / just flash-app
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages =
            with pkgs;
            [
              # Installs the toolchain pinned in rust-toolchain.toml
              # (1.96.0 + thumbv6m-none-eabi) on first use.
              rustup
              just
              # stdenv already provides the host C linker (`cc`) for build
              # scripts and host tests.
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
        };
      });

      formatter = forAllSystems (pkgs: pkgs.nixfmt);
    };
}
