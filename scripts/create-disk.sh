#!/bin/bash
set -e

echo "Creating virtual disk..."

# Create a 100MB disk image
dd if=/dev/zero of=disk.img bs=1M count=100

# Create FAT32 filesystem
mkfs.fat -F 32 -n "SNAPBOOT" disk.img

# Mount the disk image
mkdir -p /tmp/snapboot-mount
sudo mount -o loop disk.img /tmp/snapboot-mount

# Copy ESP contents
sudo cp -r disk/esp/* /tmp/snapboot-mount/

# Unmount
sudo umount /tmp/snapboot-mount
rmdir /tmp/snapboot-mount

echo "Virtual disk created: disk.img"
