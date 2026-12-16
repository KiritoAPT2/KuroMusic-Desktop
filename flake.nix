{
  description = "KuroMusic Desktop - native GPU-drawn music player";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      forAllSystems = nixpkgs.lib.genAttrs systems;

      mkKuroMusic =
        pkgs:
        let
          inherit (pkgs) lib stdenv;
          cargoToml = lib.importTOML ./native/Cargo.toml;

          # lindera downloads its japanese dictionary while building, which the nix sandbox can't, so it's fetched here and seeded into its cache
          ipadicArchive = pkgs.fetchurl {
            url = "https://lindera.dev/mecab-ipadic-2.7.0-20250920.tar.gz";
            hash = "sha256-p7qfZF/+cJTlauHEqB0QDfj7seKLvheSYi6XKOFi2z0=";
          };

          linuxRuntimeLibs = with pkgs; [
            alsa-lib
            vulkan-loader
            wayland
            libxkbcommon
            libx11
            libxcb
            libxcursor
            libxrandr
            libxi
          ];

          desktopItem = pkgs.makeDesktopItem {
            name = "kuromusic";
            exec = "kuromusic";
            icon = "kuromusic";
            desktopName = "KuroMusic";
            comment = "Native desktop music player";
            terminal = false;
            categories = [
              "AudioVideo"
              "Audio"
              "Music"
              "Player"
            ];
            startupWMClass = "kuromusic";
          };
        in
        pkgs.rustPlatform.buildRustPackage {
          pname = "kuromusic";
          version = cargoToml.package.version;

          src = lib.fileset.toSource {
            root = ./.;
            fileset = lib.fileset.unions [
              ./core
              ./native
              ./LICENSE
            ];
          };

          cargoRoot = "native";
          buildAndTestSubdir = "native";
          cargoLock.lockFile = ./native/Cargo.lock;

          nativeBuildInputs = [
            pkgs.makeBinaryWrapper
            pkgs.pkg-config
          ]
          ++ lib.optionals stdenv.hostPlatform.isLinux [
            pkgs.copyDesktopItems
          ];

          buildInputs = [
            pkgs.sqlite
          ]
          ++ lib.optionals stdenv.hostPlatform.isLinux [
            pkgs.alsa-lib
          ];

          desktopItems = lib.optionals stdenv.hostPlatform.isLinux [
            desktopItem
          ];

          preConfigure = ''
            export LINDERA_BUILD_DICTIONARY_FROM_SOURCE=1
            export LINDERA_BUILD_DICTIONARY_CACHE_DIR="$TMPDIR/lindera-cache"
            mkdir -p "$LINDERA_BUILD_DICTIONARY_CACHE_DIR/7.2.0-fmt3"
            cp "${ipadicArchive}" \
              "$LINDERA_BUILD_DICTIONARY_CACHE_DIR/7.2.0-fmt3/mecab-ipadic-2.7.0-20250920.tar.gz"
          '';

          postInstall = ''
            mv "$out/bin/kuro-native" "$out/bin/kuromusic"
          ''
          + lib.optionalString stdenv.hostPlatform.isLinux ''
            install -Dm644 native/assets/app-icons/32x32.png \
              "$out/share/icons/hicolor/32x32/apps/kuromusic.png"
            install -Dm644 native/assets/app-icons/128x128.png \
              "$out/share/icons/hicolor/128x128/apps/kuromusic.png"
            install -Dm644 native/assets/app-icons/128x128@2x.png \
              "$out/share/icons/hicolor/256x256/apps/kuromusic.png"
            install -Dm644 native/assets/app-icons/icon.png \
              "$out/share/pixmaps/kuromusic.png"
            install -Dm644 LICENSE \
              "$out/share/licenses/kuromusic/LICENSE"
          '';

          postFixup =
            lib.optionalString stdenv.hostPlatform.isLinux ''
              patchelf --add-rpath "${lib.makeLibraryPath linuxRuntimeLibs}" "$out/bin/kuromusic"
            ''
            + ''
              wrapProgram "$out/bin/kuromusic" \
                --suffix PATH : "${
                  lib.makeBinPath ([ pkgs.ffmpeg ] ++ lib.optionals stdenv.hostPlatform.isLinux [ pkgs.xdg-utils ])
                }"
            '';

          meta = {
            description = "KuroMusic for your computer, drawn natively on the GPU";
            homepage = "https://github.com/KiritoAPT2/KuroMusic-Desktop";
            license = lib.licenses.gpl3Only;
            mainProgram = "kuromusic";
            platforms = systems;
          };
        };
    in
    {
      packages = forAllSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
          kuro = mkKuroMusic pkgs;
        in
        {
          default = kuro;
          inherit kuro;
        }
      );

      apps = forAllSystems (system: {
        default = {
          type = "app";
          program = nixpkgs.lib.getExe self.packages.${system}.default;
          meta = self.packages.${system}.default.meta;
        };
        kuro = self.apps.${system}.default;
      });

      overlays.default = final: _prev: {
        kuro = mkKuroMusic final;
      };

      devShells = forAllSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
          inherit (pkgs) lib stdenv;
          linuxLibs = with pkgs; [
            alsa-lib
            vulkan-loader
            wayland
            libxkbcommon
            libx11
            libxcb
            libxcursor
            libxrandr
            libxi
          ];
        in
        {
          default = pkgs.mkShell {
            packages =
              with pkgs;
              [
                cargo
                rustc
                rustfmt
                clippy
                ffmpeg
                pkg-config
              ];

            buildInputs = [
              pkgs.sqlite
            ]
            ++ lib.optionals stdenv.hostPlatform.isLinux linuxLibs;

            env = lib.optionalAttrs stdenv.hostPlatform.isLinux {
              LD_LIBRARY_PATH = lib.makeLibraryPath linuxLibs;
            };
          };
        }
      );
    };
}
