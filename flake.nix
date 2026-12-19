{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = { nixpkgs, rust-overlay, ... }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; overlays = [ rust-overlay.overlays.default ]; };
      rust = pkgs.rust-bin.stable.latest.default.override {
        targets = [ "wasm32-unknown-unknown" ];
        extensions = [ "rust-src" "rust-analyzer" ];
      };
      # SDL3 in nixpkgs is a split-output derivation: the default `out` holds
      # only share/, so the loader and linker need `lib` and `dev` explicitly.
      sdlLibs = with pkgs; [ sdl3 ];
    in {
      devShells.${system}.default = pkgs.mkShell {
        packages = with pkgs; [
          rust cargo-leptos cargo-generate
          wasm-bindgen-cli dart-sass binaryen
          pkg-config openssl
          sdl3 sdl3.dev
        ];

        # sdl3-sys finds the library through pkg-config; `sdl3.dev` carries the
        # .pc file while the shared object itself lives in `sdl3.lib`.
        PKG_CONFIG_PATH = "${pkgs.sdl3.dev}/lib/pkgconfig";

        # Needed at run time: SDL3 is linked dynamically and dlopens backends.
        LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath sdlLibs;
      };
    };
}
