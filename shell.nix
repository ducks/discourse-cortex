{ pkgs ? import <nixpkgs> {} }:
pkgs.mkShell {
  packages = with pkgs; [ python3 gnumake git cargo rustc rustfmt clippy ];
}
