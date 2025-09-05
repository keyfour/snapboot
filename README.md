# SnapBoot

An experimental UEFI bootloader written in Rust, designed to explore instant boot technology through kernel state snapshots.

## Overview

SnapBoot is an early-stage research project exploring the possibility of faster boot times by creating compressed memory snapshots of loaded kernel states. This is experimental software in active development.

## Current Status

**Currently implemented:**
- ✅ Basic UEFI environment setup
- ✅ UEFI boot services integration 
- ✅ System information display
- ✅ Memory allocation testing
- ✅ File system protocol discovery

**In development:**
- 🚧 Configuration file parsing
- 🚧 Kernel loading mechanisms
- 🚧 ESP file system operations

**Planned:**
- Memory snapshot engine
- LZ4 compression
- Snapshot storage and restoration
- Boot time optimization

## Quick Start

### Prerequisites

- Rust toolchain with `x86_64-unknown-uefi` target
- QEMU with UEFI support (edk2-ovmf package)
- Arch Linux development environment

### Build and Test

```bash
# Install Rust UEFI target
rustup target add x86_64-unknown-uefi

# Clone repository
git clone https://github.com/yourusername/snapboot
cd snapboot

# Build
./scripts/build.sh

# Test in QEMU
./scripts/run-qemu.sh
```

## Development

This project follows a modular development approach with independent, testable components. See the technical requirements document for the complete implementation plan.

### Project Structure

```
snapboot/
├── src/
│   ├── main.rs          # Main UEFI entry point
│   └── lib.rs           # Library modules (future)
├── scripts/
│   ├── build.sh         # Build script
│   └── run-qemu.sh      # QEMU test runner
└── tests/               # Integration tests (future)
```

## Goals

- Explore kernel state snapshot techniques for faster boot times
- Demonstrate memory-safe UEFI bootloader development in Rust
- Create a foundation for advanced boot optimization research

## Contributing

This is an experimental research project. The architecture is evolving rapidly as we explore different approaches to boot optimization.

## License

Licensed under the MIT License. See [LICENSE](LICENSE) for details.

## Disclaimer

**This is experimental software.** Do not use on production systems. Always maintain working backups of your bootloader configuration.
