{
  description = "Minimal Rust + WASM website with a reproducible Nix development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = { self, nixpkgs, flake-utils, rust-overlay }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };

        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          targets = [ "wasm32-unknown-unknown" ];
          extensions = [
            "clippy"
            "rust-analyzer"
            "rust-src"
            "rustfmt"
          ];
        };

        webTooling = with pkgs; [
          binaryen
          dart-sass
          trunk
          wasm-bindgen-cli
          wasm-pack
        ];

        devTools = with pkgs; [
          bacon
          cargo-audit
          cargo-deny
          cargo-edit
          cargo-nextest
          nodejs_22
        ];

        nativeBuildInputs = [ rustToolchain ] ++ webTooling ++ devTools;

        runtimeInputs = with pkgs; [
          openssl
          pkg-config
        ];
      in
      {
        devShells.default = pkgs.mkShell {
          packages = nativeBuildInputs ++ runtimeInputs;

          env = {
            CARGO_BUILD_TARGET = "wasm32-unknown-unknown";
            RUST_BACKTRACE = "1";
          };

          shellHook = ''
            export CARGO_TARGET_DIR="$PWD/target"
            export TRUNK_BUILD_PUBLIC_URL="/"
            alias site-dev="trunk serve"
            alias site-build="trunk build --release"

            cat <<'EOF'
            Rust + WASM development shell

            Primary commands:
              trunk serve
              trunk build --release
              cargo check --target wasm32-unknown-unknown

            Note:
              This project is a browser app. Running `cargo run` directly will try to execute a
              non-native target or a native build of browser-only crates and can panic.
            EOF
          '';
        };

        packages.default = pkgs.stdenvNoCC.mkDerivation {
          pname = "cool-website";
          version = "0.1.0";
          src = ./.;

          nativeBuildInputs = [ rustToolchain ] ++ webTooling;

          buildPhase = ''
            export HOME="$TMPDIR"
            export CARGO_TARGET_DIR="$TMPDIR/target"
            trunk build --release --dist "$TMPDIR/dist"
          '';

          installPhase = ''
            mkdir -p "$out"
            cp -r "$TMPDIR/dist"/. "$out"/
          '';
        };

        formatter = pkgs.nixpkgs-fmt;

        checks = {
          website-build = self.packages.${system}.default;
        };
      });
}
