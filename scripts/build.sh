#!/bin/bash
set -e

echo "Building SnapBoot..."

# Build the UEFI executable
cargo build --target x86_64-unknown-uefi --release

# Create output directory
mkdir -p disk/esp/EFI/BOOT

# Copy the executable to the ESP
cp target/x86_64-unknown-uefi/release/snapboot.efi disk/esp/EFI/BOOT/BOOTX64.EFI

echo "Build complete. UEFI executable at disk/esp/EFI/BOOT/BOOTX64.EFI"
