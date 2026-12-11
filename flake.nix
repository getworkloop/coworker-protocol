{
  description = "RBel development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    rust-overlay.inputs.nixpkgs.follows = "nixpkgs";
  };

  outputs = { nixpkgs, rust-overlay, ... }: {
    devShells = nixpkgs.lib.genAttrs [ "aarch64-darwin" "x86_64-linux" ] (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };

        rust = pkgs.rust-bin.stable.latest.minimal.override {
          targets = [ "wasm32-wasip1" ];
          extensions = [ "llvm-tools-preview" ];
        };
      in
      {
        default = pkgs.mkShell {
          packages = [ rust pkgs.wasmtime pkgs.python3 pkgs.ripgrep ];
        };
        pgo = pkgs.mkShell {
          packages = [
            (pkgs.rust-bin.stable.latest.minimal.override { extensions = [ "llvm-tools-preview" ]; })
            pkgs.python3
          ];
        };
      }
    );
  };
}
