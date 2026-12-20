{ pkgs ? import <nixpkgs> {} }:
pkgs.mkShell {
  packages = with pkgs; [ python3 nodejs socat gnumake git cargo rustc rustfmt clippy ];
}
