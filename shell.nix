# `nix-shell`: the same dev shell as `nix develop` (nix/devshell.nix), with
# nixpkgs pinned by flake.lock. Works without flakes, and on clones that use
# git's SHA-256 object format, which Nix's flake fetcher cannot read yet.
let
  locked = (builtins.fromJSON (builtins.readFile ./flake.lock)).nodes.nixpkgs.locked;
  nixpkgs = builtins.fetchTarball {
    url = "https://github.com/${locked.owner}/${locked.repo}/archive/${locked.rev}.tar.gz";
    sha256 = locked.narHash;
  };
in
import ./nix/devshell.nix { pkgs = import nixpkgs { }; }
