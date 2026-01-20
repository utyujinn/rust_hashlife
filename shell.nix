{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  buildInputs = with pkgs; [
    # Rust toolchain
    cargo
    rustc

    # GUI dependencies for egui/eframe
    pkg-config

    # X11 and Wayland libraries
    xorg.libX11
    xorg.libXcursor
    xorg.libXrandr
    xorg.libXi
    xorg.libxcb

    # XKB for keyboard input
    libxkbcommon

    # Graphics libraries
    vulkan-loader
    libGL

    # Wayland support
    wayland

    # Additional rendering libraries
    libxkbcommon
  ];

  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (with pkgs; [
    libGL
    vulkan-loader
    xorg.libX11
    xorg.libXcursor
    xorg.libXi
    xorg.libXrandr
    libxkbcommon
    wayland
  ]);

  shellHook = ''
    export RUST_BACKTRACE=1
  '';
}
