{
  description = "Development shell for the Zed OWL 2 Functional Syntax extension";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          inherit system;
        };
      in {
        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            git
            nodejs_24
            rustc
          ];

          shellHook = ''
            export npm_config_cache="$PWD/.npm-cache"
            export PATH="$PWD/node_modules/.bin:$PATH"
          '';
        };
      });
}
