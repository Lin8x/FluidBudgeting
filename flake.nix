{
  description = "FluidBudgeting: private, automatic budgeting";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      # Filled in by scripts/render-manifests.sh on every release.
      release = builtins.fromJSON (builtins.readFile ./packaging/nix/release.json);
    in
    {
      packages = forAll (pkgs:
        let
          arch = if pkgs.stdenv.hostPlatform.isAarch64 then "aarch64" else "x86_64";
          desktop = pkgs.appimageTools.wrapType2 {
            pname = "fluidbudgeting";
            inherit (release) version;
            src = pkgs.fetchurl {
              url = "https://github.com/Lin8x/FluidBudgeting/releases/download/v${release.version}/FluidBudgeting-linux-${arch}.AppImage";
              sha256 = release.appimage.${arch};
            };
            extraInstallCommands = ''
              install -Dm644 ${./packaging/linux/io.github.lin8x.fluidbudgeting.desktop} $out/share/applications/io.github.lin8x.fluidbudgeting.desktop
              install -Dm644 ${./apps/desktop/src-tauri/icons/128x128 + "@2x.png"} $out/share/icons/hicolor/256x256/apps/io.github.lin8x.fluidbudgeting.png
            '';
            meta = with pkgs.lib; {
              description = "Private, automatic budgeting";
              homepage = "https://github.com/Lin8x/FluidBudgeting";
              license = licenses.asl20;
              mainProgram = "fluidbudgeting";
              platforms = systems;
            };
          };
          # The sync server builds from source.
          server = pkgs.rustPlatform.buildRustPackage {
            pname = "fluidbudgeting-server";
            version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.version;
            src = ./.;
            cargoLock.lockFile = ./Cargo.lock;
            cargoBuildFlags = [ "-p" "fluidbudgeting-server" ];
            cargoTestFlags = [ "-p" "fluidbudgeting-server" ];
            meta = with pkgs.lib; {
              description = "FluidBudgeting end-to-end encrypted sync server";
              license = licenses.asl20;
              mainProgram = "fluidbudgeting-server";
            };
          };
        in
        { default = desktop; fluidbudgeting = desktop; fluidbudgeting-server = server; });

      nixosModules.server = { config, lib, pkgs, ... }:
        let cfg = config.services.fluidbudgeting; in
        {
          options.services.fluidbudgeting = {
            enable = lib.mkEnableOption "FluidBudgeting sync server";
            port = lib.mkOption { type = lib.types.port; default = 8080; };
            environment = lib.mkOption { type = lib.types.attrsOf lib.types.str; default = { }; description = "Extra FB_* settings (see docs/self-hosting.md)."; };
          };
          config = lib.mkIf cfg.enable {
            systemd.services.fluidbudgeting = {
              wantedBy = [ "multi-user.target" ];
              after = [ "network-online.target" ];
              environment = { FB_PORT = toString cfg.port; FB_DATA_DIR = "/var/lib/fluidbudgeting"; FB_WEB_DIR = ""; } // cfg.environment;
              serviceConfig = {
                ExecStart = "${self.packages.${pkgs.system}.fluidbudgeting-server}/bin/fluidbudgeting-server";
                DynamicUser = true;
                StateDirectory = "fluidbudgeting";
                NoNewPrivileges = true;
                ProtectSystem = "strict";
                ProtectHome = true;
                PrivateTmp = true;
                Restart = "on-failure";
              };
            };
          };
        };

      devShells = forAll (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [ rustup nodejs_22 pkg-config webkitgtk_4_1 gtk3 librsvg openssl wasm-bindgen-cli git-cliff ];
        };
      });
    };
}
