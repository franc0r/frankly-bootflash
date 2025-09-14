# Frankly Bootflash Tool

This Rust CLI tool flashes the Francor Frankly-Bootloader to blank microcontrollers, enabling them to receive firmware updates via the Frankly update tool.

## Features

- **ELF Processing**: Parses bootloader ELF files and modifies device identification data
- **Hardware Programming**: Uses probe-rs for reliable STM32 chip programming
- **Safe Operations**: Detects existing device data and prompts for confirmation before overwriting
- **Testing Support**: Comprehensive dry-run mode for testing without hardware
- **Production Ready**: Automatic production date calculation and validation

## Installation

```bash
cargo build --release
```

## Commands

### Flash Command

Programs a bootloader ELF file to a target microcontroller:

```bash
frankly-bootflash flash --chip <CHIP> --elf-file <FILE> --vendor-id <ID> --product-id <ID> [OPTIONS]
```

**Required Arguments:**
- `--chip <CHIP>`: Target chip name for probe-rs (e.g., STM32F103C8)
- `--elf-file <FILE>`: ELF file containing the bootloader
- `--vendor-id <ID>`: 32-bit unsigned vendor identifier (decimal or hex with 0x prefix)
- `--product-id <ID>`: 32-bit unsigned product identifier (decimal or hex with 0x prefix)

**Optional Arguments:**
- `--device-ident-variable <VAR>`: Device identification variable name (default: `__DEVICE_IDENT__`)
- `--dry-run`: Simulate all operations without actual flashing
- `--verbose` / `-v`: Enable detailed progress information and step-by-step output

**Example:**
```bash
# Flash to real hardware (using hex values)
frankly-bootflash flash --chip STM32F103C8 --elf-file bootloader.elf --vendor-id 0x12345678 --product-id 0x87654321

# Flash to real hardware (using decimal values)
frankly-bootflash flash --chip STM32F103C8 --elf-file bootloader.elf --vendor-id 305419896 --product-id 2271560481

# Test without hardware (dry-run with hex values)
frankly-bootflash flash --chip STM32F103C8 --elf-file bootloader.elf --vendor-id 0x12345678 --product-id 0x87654321 --dry-run

# Verbose output for detailed information
frankly-bootflash flash --chip STM32F103C8 --elf-file bootloader.elf --vendor-id 0x12345678 --product-id 0x87654321 --verbose
```

### Create Sample ELF

Creates a sample ELF file for testing purposes:

```bash
frankly-bootflash create-sample-elf --output <FILE>
```

**Example:**
```bash
frankly-bootflash create-sample-elf --output test_bootloader.elf
```

## Testing Without Hardware

The tool includes comprehensive testing capabilities that don't require physical hardware:

1. **Create a test ELF file:**
   ```bash
   frankly-bootflash create-sample-elf --output test.elf
   ```

2. **Run in dry-run mode:**
   ```bash
   frankly-bootflash flash --chip STM32F103C8 --elf-file test.elf --vendor-id 0x12345678 --product-id 0x87654321 --dry-run
   ```

The dry-run mode validates:
- ELF file parsing and section identification
- Device identification data modification
- Production date calculation
- All error handling and user interactions

## Device Identification Process

The tool modifies the device identification array in the `._dev_ident` section with:

- **Vendor ID**: 32-bit identifier provided via command line
- **Product ID**: 32-bit identifier provided via command line
- **Production Date**: Automatically calculated as seconds since January 1, 2020
- **Unused**: Reserved field (set to 0xFFFFFFFF)

The bootloader must contain an uninitialized device identification array:

Requirement for the bootloader-application, how the device identification has to look like:

```C
/**
 * Device identification index
 */
enum DeviceIdentIdx {
  DEV_IDENT_VENDOR_ID = 0U,
  DEV_IDENT_PRODUCT_ID = 1U,
  DEV_IDENT_PRODUCTION_DATE = 2U,
};

/*
 * This array contains the device identification information, which is stored in a extra section in the flash
 * memory. The default value is 0xFFFFFFFFU for uninitialized flash.
 * The data is written during the flash process.
 */
#pragma pack(push, 1)
volatile uint32_t __DEVICE_IDENT__[4U]
    __attribute__((section("._dev_ident"))) = {0xFFFFFFFFU, 0xFFFFFFFFU, 0xFFFFFFFFU, 0xFFFFFFFFU};
#pragma pack(pop)
```

## Development

### Build Commands

```bash
# Build for development
cargo build

# Build for release
cargo build --release

# Run tests
cargo test

# Check code without building
cargo check

# Format code
cargo fmt

# Lint code
cargo clippy
```

### Architecture

The tool is built with a modular Rust architecture:

- **CLI Module**: Command-line argument parsing with `clap`
- **ELF Processor**: ELF file parsing and modification using `goblin`
- **Device Identification**: Data structures and production date calculation
- **Flasher**: probe-rs integration for hardware programming
- **Test Utils**: Sample ELF generation for testing

### Dependencies

- `clap` v4.4 - CLI argument parsing
- `goblin` v0.10 - ELF file manipulation
- `probe-rs` v0.25 - Microcontroller programming
- `anyhow` v1.0 - Error handling
- `chrono` v0.4 - Date/time calculations
- `tempfile` v3.0 - Temporary file handling

## Hardware Support

- **Primary Target**: STM32 microcontrollers
- **Debug Probes**: All probe-rs supported debuggers (ST-Link, J-Link, DAPLink, etc.)
- **Programming Interface**: SWD/JTAG via probe-rs

## Related repositories

- [Frankly-Bootloader](https://github.com/franc0r/frankly_bootloader)
- [Frankly-FW-Update-CLI](https://github.com/franc0r/frankly_fw_update_cli)
- [Frankly-Bootloader Examples](https://github.com/franc0r/frankly_bootloader_examples)