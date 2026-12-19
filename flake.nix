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
      # vl-convert's command-line tool isn't in nixpkgs, so use its prebuilt
      # release. Add a platform here to support it.
      vlConvert = {
        version = "1.9.0";
        assets = {
          aarch64-darwin = {
            name = "vl-convert_osx-arm64.zip";
            hash = "sha256-cZdofppoJeTDdEgnF53Aef9ET98lugkZog6ZJIK9Km8=";
          };
        };
      };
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
        // lib.optionalAttrs (vlConvert.assets ? ${system}) {
          vl-convert = pkgs.stdenvNoCC.mkDerivation {
            pname = "vl-convert";
            inherit (vlConvert) version;
            src = pkgs.fetchzip {
              url = "https://github.com/vega/vl-convert/releases/download/v${vlConvert.version}/${vlConvert.assets.${system}.name}";
              inherit (vlConvert.assets.${system}) hash;
              stripRoot = false;
            };
            installPhase = ''
              install -Dm755 bin/vl-convert $out/bin/vl-convert
            '';
          };
        }
      );

      devShells = forAllSystems (
        system: pkgs: {
          default = pkgs.mkShell {
            packages = [
              pkgs.nushell
              pkgs.nodejs_24
              pkgs.pnpm
              pkgs.cargo
              pkgs.rustc
              pkgs.clippy
              pkgs.rustfmt
            ]
            # Only the line chart prototype in docs/research uses vl-convert.
            ++ lib.optional (self.packages.${system} ? vl-convert) self.packages.${system}.vl-convert;
          };
        }
      );
    };
}
