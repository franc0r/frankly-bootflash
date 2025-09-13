# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Rust CLI tool called `frankly-bootflash` that flashes the Francor Frankly-Bootloader to blank microcontrollers. The tool:

- Takes an ELF file containing the bootloader
- Updates device identification data (vendor ID, product ID, production date)
- Flashes the modified bootloader to STM32 chips using probe-rs and cargo flash
- Manages a device identification array stored in a special flash section

## Development Commands

### Build
```bash
cargo build
```

### Run
```bash
cargo run
```

### Build for release
```bash
cargo build --release
```

### Check code without building
```bash
cargo check
```

### Run tests
```bash
cargo test
```

### Format code
```bash
cargo fmt
```

### Lint code
```bash
cargo clippy
```

## CLI Usage

```bash
frankly-bootflash flash --elf-file $ELF_FILENAME --vendor-id $VENDOR_ID --product-id $PRODUCT_ID --device-ident-variable $DEVICE_IDENT_VAR_NAME
```

Arguments:
- `chip $CHIP_NAME` - Target chip name
- `vendor-id` - 32-bit unsigned int vendor identifier
- `product-id` - 32-bit unsigned int product identifier
- `elf-file` - ELF file containing the bootloader
- `device-ident` - Device ident variable name (optional; default: `__DEVICE_IDENT__`)

## Project Structure

- `src/main.rs` - Main CLI entry point (currently placeholder)
- `Cargo.toml` - Project configuration with Rust 2024 edition

## Architecture Notes

The tool needs to implement:

1. **ELF File Processing**: Parse ELF files to locate and modify the device identification array
2. **Device Identification Management**:
   - Find the `__DEVICE_IDENT__` variable in the `._dev_ident` section
   - Check if identification data already exists (not 0xFFFFFFFF)
   - Update with vendor ID, product ID, and calculated production date (seconds since 01.01.2020)
3. **Flash Programming**: Use probe-rs/cargo flash to program STM32 chips
4. **CLI Interface**: Command-line argument parsing and user interaction

The device identification array structure (from bootloader C code):
```c
volatile uint32_t __DEVICE_IDENT__[4U] __attribute__((section("._dev_ident"))) =
    {0xFFFFFFFFU, 0xFFFFFFFFU, 0xFFFFFFFFU, 0xFFFFFFFFU};
```

Array indices: [0] = vendor_id, [1] = product_id, [2] = production_date, [3] = unused