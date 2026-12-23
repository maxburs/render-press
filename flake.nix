{
  description = "render-press: charts drawn inline in the terminal from Nushell and bash";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  outputs =
    { self, nixpkgs }:
    let
      inherit (nixpkgs) lib;
      # Nixpkgs 26.11 dropped x86_64-darwin, so the pinned nixpkgs-unstable
      # can't build for it.
      systems = [
        "aarch64-darwin"
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = f: lib.genAttrs systems (system: f system nixpkgs.legacyPackages.${system});
    in
    {
      packages = forAllSystems (
        system: pkgs:
        let
          render = pkgs.rustPlatform.buildRustPackage {
            pname = "render-press";
            inherit ((lib.importTOML ./Cargo.toml).package) version;
            src = lib.fileset.toSource {
              root = ./.;
              fileset = lib.fileset.unions [
                ./Cargo.toml
                ./Cargo.lock
                ./src
                ./assets
                (lib.fileset.maybeMissing ./render)
              ];
            };
            cargoLock.lockFile = ./Cargo.lock;
            # CI runs the tests; skipping them here keeps installs quick.
            doCheck = false;
            meta = {
              description = "Charts from tables, drawn inline in the terminal";
              homepage = "https://github.com/maxburs/render-press";
              license = lib.licenses.mit;
              mainProgram = "render";
            };
          };
        in
        {
          default = render;
          inherit render;
        }
      );

      devShells = forAllSystems (
        system: pkgs: {
          default = pkgs.mkShell {
            packages = [
              pkgs.nushell
              # For the dataframe tests, at the same version as Nushell.
              pkgs.nushellPlugins.polars
              pkgs.nodejs_24
              pkgs.pnpm
              pkgs.cargo
              pkgs.rustc
              pkgs.clippy
              pkgs.rustfmt
              pkgs.typos
            ];
          };
        }
      );
    };
}
