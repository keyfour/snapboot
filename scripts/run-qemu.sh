#!/bin/bash

# Default values
DISK_IMAGE="disk.img"
MEMORY="512M"
DISPLAY="-nographic"
DEBUG=""

# Parse command line arguments
while [[ $# -gt 0 ]]; do
  case $1 in
  --disk)
    DISK_IMAGE="$2"
    shift 2
    ;;
  --memory)
    MEMORY="$2"
    shift 2
    ;;
  --gui)
    DISPLAY=""
    shift
    ;;
  --debug)
    DEBUG="-s -S"
    shift
    ;;
  *)
    echo "Unknown option: $1"
    exit 1
    ;;
  esac
done

echo "Starting QEMU with UEFI..."
echo "Disk: $DISK_IMAGE"
echo "Memory: $MEMORY"

# Build first
./scripts/build.sh

# Create disk if it doesn't exist
if [ ! -f "$DISK_IMAGE" ]; then
  ./scripts/create-disk.sh
fi

# Create a writable copy of OVMF_VARS
OVMF_VARS_TEMP="./OVMF_VARS_temp.fd"
cp /usr/share/edk2-ovmf/x64/OVMF_VARS.4m.fd "$OVMF_VARS_TEMP"

# Run QEMU
qemu-system-x86_64 \
  -machine q35 \
  -cpu qemu64 \
  -m "$MEMORY" \
  -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2-ovmf/x64/OVMF_CODE.4m.fd \
  -drive if=pflash,format=raw,file="$OVMF_VARS_TEMP" \
  -drive format=raw,file="$DISK_IMAGE" \
  $DISPLAY \
  $DEBUG

# Clean up temporary VARS file
rm -f "$OVMF_VARS_TEMP"
