{
  description = "link-picker の依存ツール (Rust と mingw-w64 で x86_64-pc-windows-gnu へ cross build する・README の図を作る python3)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      inherit (nixpkgs) lib;

      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = lib.genAttrs systems;
    in
    {
      formatter = forAllSystems (system: nixpkgs.legacyPackages.${system}.nixfmt);

      devShells = forAllSystems (
        system:
        let
          pkgs = import nixpkgs {
            inherit system;
            overlays = [ rust-overlay.overlays.default ];
          };
          # repo の root の rust-toolchain.toml と同じ版にそろえる
          rust = pkgs.rust-bin.stable."1.100.1".minimal.override {
            extensions = [
              "clippy"
              "rustfmt"
            ];
            targets = [ "x86_64-pc-windows-gnu" ];
          };
          mingw = pkgs.pkgsCross."mingw-msvcrt-x86_64";
        in
        {
          default = pkgs.mkShell {
            packages = [
              rust
              mingw.stdenv.cc
              # README の動く SVG を作る script (docs/images/make_readme_svgs.py。標準ライブラリだけ)
              pkgs.python3
            ];
            CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "${mingw.stdenv.cc}/bin/x86_64-w64-mingw32-gcc";
            CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = "-L native=${mingw.windows.pthreads}/lib";
          };
        }
      );
    };
}
