{
  description = "render-press: charts drawn inline in the terminal from Nushell and bash";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  outputs =
    { self, nixpkgs }:
    let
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
      forAllSystems =
        f:
        nixpkgs.lib.genAttrs (builtins.attrNames vlConvert.assets) (
          system: f system nixpkgs.legacyPackages.${system}
        );
    in
    {
      packages = forAllSystems (
        system: pkgs: {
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
              self.packages.${system}.vl-convert
            ];
          };
        }
      );
    };
}
