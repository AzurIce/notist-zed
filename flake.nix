{
  description = "Notist Zed extension development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      nixpkgs,
      flake-utils,
      rust-overlay,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ (import rust-overlay) ];
        };
        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          targets = [ "wasm32-wasip2" ];
        };
        sdkLibraries = pkgs.lib.makeLibraryPath [ pkgs.stdenv.cc.cc.lib pkgs.ncurses ];
        # Set the libraries at the compiler boundary, independent of the
        # environment Zed loads from the user's login shell after startup.
        wasiSdkLauncher = pkgs.writeShellScriptBin "clang" ''
          sdk="''${ZED_WASI_SDK_PATH:-''${XDG_DATA_HOME:-$HOME/.local/share}/zed/extensions/build/wasi-sdk}"
          if [ ! -x "$sdk/bin/clang" ]; then
            echo "WASI SDK not found at $sdk; install it through Zed first or set ZED_WASI_SDK_PATH" >&2
            exit 1
          fi
          export LD_LIBRARY_PATH="${sdkLibraries}''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
          exec "$sdk/bin/clang" "$@"
        '';
      in
      {
        devShells.default = pkgs.mkShell {
          packages = [
            rustToolchain
            pkgs.python3
            pkgs.git
            # Native validation compiles the pinned Tree-sitter C parsers.
            pkgs.stdenv.cc
            # For inspecting and iterating on the grammar checkout.
            pkgs.tree-sitter
            pkgs.nodejs
          ];
          shellHook = pkgs.lib.optionalString pkgs.stdenv.hostPlatform.isLinux ''
            export WASI_SDK_PATH="${wasiSdkLauncher}"
          '';
        };
      }
    );
}
