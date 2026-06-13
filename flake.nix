{
  description = "Colemak-DH Typing Tutor - GPUI-based desktop app";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
      in
      {
        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs; [
            # GPUI system dependencies
            fontconfig
            freetype
            pkg-config
            openssl

            # Wayland
            wayland
            wayland-protocols
            libxkbcommon

            # X11
            libx11
            libxcursor
            libxrandr
            libxi
            libxcb

            # Vulkan (for wgpu)
            vulkan-loader
            vulkan-headers
            vulkan-validation-layers

            # Other
            libGL
            alsa-lib
            sqlite
          ];

          nativeBuildInputs = with pkgs; [
            pkg-config
            cmake
          ];

          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (with pkgs; [
            vulkan-loader
            wayland
            libxkbcommon
            libGL
            fontconfig
            freetype
            libx11
            libxcursor
            libxrandr
            libxi
            libxcb
          ]);

          FONTCONFIG_FILE = "${pkgs.fontconfig.out}/etc/fonts/fonts.conf";
        };
      });
}
