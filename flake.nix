{
  description = "Grim Snek: open firmware for the Razer DeathAdder V2";

  # Optional dev shell with every tool the justfile and docs use
  # (nix/devshell.nix). Nothing requires it; `just` works with the same
  # tools installed any other way (docs/BUILD.md).
  #
  #   nix develop        # then: just build / just test / just flash-app
  #   nix-shell          # the same shell (shell.nix), e.g. on a SHA-256 clone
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
        default = import ./nix/devshell.nix { inherit pkgs; };
      });

      formatter = forAllSystems (pkgs: pkgs.nixfmt);
    };
}
