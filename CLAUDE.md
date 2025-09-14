# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a complete Rust CLI tool called `frankly-bootflash` that safely flashes the Francor Frankly-Bootloader to microcontrollers. The tool:

- Parses ELF files and locates device identification sections using goblin
- Reads existing device identification data from both ELF files and target hardware
- Provides interactive prompts for safe overwrite/preservation of existing data
- Updates device identification data (vendor ID, product ID, production date)
- Flashes bootloaders to STM32 chips using probe-rs with comprehensive error handling
- Supports both verbose and concise output modes
- Includes dry-run mode for testing without hardware
- Validates hexadecimal and decimal input with 32-bit range checking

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

### Flash Command
```bash
frankly-bootflash flash --chip $CHIP_NAME --elf-file $ELF_FILENAME --vendor-id $VENDOR_ID --product-id $PRODUCT_ID [OPTIONS]
```

**Required Arguments:**
- `--chip` - Target chip name for probe-rs (e.g., STM32F103C8, STM32G431RB)
- `--elf-file` - ELF file containing the bootloader
- `--vendor-id` - 32-bit vendor identifier (supports hex with 0x prefix or decimal)
- `--product-id` - 32-bit product identifier (supports hex with 0x prefix or decimal)

**Optional Arguments:**
- `--device-ident-variable` - Device ident variable name (default: `__DEVICE_IDENT__`)
- `--dry-run` - Simulate operations without actual flashing
- `--verbose` / `-v` - Enable detailed progress output
- `--overwrite-identification` - Automatically overwrite existing device identification without prompting
- `--keep-identification` - Keep existing device identification without prompting (mutually exclusive with `--overwrite-identification`)

### Auto Command (Production Mode)
```bash
frankly-bootflash auto --chip $CHIP_NAME --elf-file $ELF_FILENAME --vendor-id $VENDOR_ID --product-id $PRODUCT_ID [OPTIONS]
```

**Required Arguments:**
- `--chip` - Target chip name for probe-rs
- `--elf-file` - ELF file containing the bootloader
- `--vendor-id` - 32-bit vendor identifier (supports hex with 0x prefix or decimal)
- `--product-id` - 32-bit product identifier (supports hex with 0x prefix or decimal)

**Optional Arguments:**
- `--device-ident-variable` - Device ident variable name (default: `__DEVICE_IDENT__`)
- `--verbose` / `-v` - Enable detailed progress output
- `--poll-interval` - Poll interval in seconds for checking new hardware (default: 2)

### Create Sample ELF Command
```bash
frankly-bootflash create-sample-elf --output $OUTPUT_FILE
```

**Examples:**
```bash
# Flash with hex values and verbose output
frankly-bootflash flash --chip STM32G431RB --elf-file bootloader.elf --vendor-id 0x12345678 --product-id 0x87654321 --verbose

# Test without hardware
frankly-bootflash flash --chip STM32F103C8 --elf-file bootloader.elf --vendor-id 305419896 --product-id 2271560481 --dry-run

# Create test ELF
frankly-bootflash create-sample-elf --output test.elf

# Erase chip completely
frankly-bootflash erase --chip STM32G431RB --verbose

# Selective erase - only bootloader sections
frankly-bootflash erase --chip STM32G431RB --elf-file bootloader.elf --verbose

# Complete chip erase
frankly-bootflash erase --chip STM32G431RB --all --verbose

# Test selective erase without actually erasing
frankly-bootflash erase --chip STM32G431RB --elf-file bootloader.elf --dry-run --verbose

# Test complete erase without actually erasing
frankly-bootflash erase --chip STM32G431RB --all --dry-run --verbose

# Automated overwrite without prompts
frankly-bootflash flash --chip STM32G431RB --elf-file bootloader.elf --vendor-id 0x12345678 --product-id 0x87654321 --overwrite-identification

# Automated keep existing identification without prompts
frankly-bootflash flash --chip STM32G431RB --elf-file bootloader.elf --vendor-id 0x12345678 --product-id 0x87654321 --keep-identification

# Automatic production mode with continuous monitoring
frankly-bootflash auto --chip STM32G431RB --elf-file bootloader.elf --vendor-id 0x12345678 --product-id 0x87654321

# Verbose auto mode with custom poll interval
frankly-bootflash auto --chip STM32F103C8 --elf-file bootloader.elf --vendor-id 0x11111111 --product-id 0x22222222 --verbose --poll-interval 5

### Erase Command
```bash
frankly-bootflash erase --chip $CHIP_NAME [--elf-file $ELF_FILENAME | --all] [OPTIONS]
```

**Required Arguments:**
- `--chip` - Target chip name for probe-rs
- **One of:**
  - `--elf-file` - ELF file to determine bootloader sections to erase (selective)
  - `--all` - Erase all flash memory on the chip (complete)

**Optional Arguments:**
- `--verbose` / `-v` - Enable detailed progress output
- `--dry-run` - Show what would be erased without actually erasing
```

## Project Structure

- `src/main.rs` - Main CLI entry point with complete execution flow and user interaction
- `src/cli.rs` - Command-line argument parsing with clap derive macros and hex/decimal validation
- `src/device_ident.rs` - Device identification data structures and production date calculation
- `src/elf_processor.rs` - ELF file parsing and modification using goblin crate
- `src/flasher.rs` - probe-rs integration for hardware programming and memory reading
- `src/test_utils.rs` - Sample ELF file generation for testing purposes
- `data/franklyboot_nucleo_g431rb.elf` - Real STM32G431RB bootloader for testing
- `Cargo.toml` - Project configuration with Rust 2024 edition and all dependencies

## Architecture Notes

The tool implements a complete bootloader flashing solution:

1. **ELF File Processing**:
   - Parses ELF files using goblin crate to locate `._dev_ident` section
   - Modifies device identification array in memory before flashing
   - Validates ELF structure and section availability

2. **Hardware Interface**:
   - Connects to STM32 chips using probe-rs with automatic probe detection
   - Reads existing device identification from target chip memory
   - Programs ELF data with proper segment handling and address mapping
   - Performs target reset after programming

3. **Smart Device Management**:
   - Detects existing device identification on both ELF and hardware
   - Three operation modes: interactive prompts, automated overwrite, automated preserve
   - Interactive prompts for overwrite confirmation with two-stage decision process
   - Automated modes with `--overwrite-identification` and `--keep-identification` flags
   - Option to preserve existing identification while flashing new bootloader
   - Safe cancellation at any stage

4. **Production-Ready Features**:
   - Automatic production date calculation (seconds since 2020-01-01)
   - Comprehensive error handling with detailed context
   - Verbose and concise output modes
   - Dry-run testing without hardware requirements
   - Hexadecimal input support with 0x prefix recognition
   - 32-bit range validation for vendor/product IDs
   - Continuous automatic mode for production environments

5. **Automatic Production Mode**:
   - Continuous monitoring for new hardware connections
   - Automatic device detection and flashing
   - Skips devices already programmed with matching identification
   - Updates production date for each device automatically
   - Configurable polling interval for hardware detection
   - Production-optimized with minimal console output

The device identification array structure (from bootloader C code):
```c
volatile uint32_t __DEVICE_IDENT__[4U] __attribute__((section("._dev_ident"))) =
    {0xFFFFFFFFU, 0xFFFFFFFFU, 0xFFFFFFFFU, 0xFFFFFFFFU};
```

Array indices: [0] = vendor_id, [1] = product_id, [2] = production_date, [3] = unused

## Implementation Status

✅ **Complete Implementation** - All features fully implemented and tested:
- ELF file parsing and modification
- Hardware connection and programming via probe-rs
- Device identification reading from target chips
- Interactive user prompts with overwrite protection
- Hexadecimal and decimal input parsing with validation
- Verbose/concise output modes
- Dry-run testing capabilities
- Sample ELF generation for testing
- Full hardware testing with STM32G431RB

## Testing

The tool includes comprehensive testing capabilities:

**Hardware Testing:**
```bash
# Test with real STM32G431RB hardware
cargo run -- flash --chip STM32G431RB --elf-file data/franklyboot_nucleo_g431rb.elf --vendor-id 0x12345678 --product-id 0x87654321 --verbose
```

**Dry-run Testing:**
```bash
# Create sample ELF and test without hardware
cargo run -- create-sample-elf --output test.elf
cargo run -- flash --chip STM32F103C8 --elf-file test.elf --vendor-id 0x11111111 --product-id 0x22222222 --dry-run --verbose
```

**User Interaction Testing:**
```bash
# Test interactive overwrite prompts (requires hardware with existing device data)
printf "n\ny\n" | cargo run -- flash --chip STM32G431RB --elf-file data/franklyboot_nucleo_g431rb.elf --vendor-id 0x33333333 --product-id 0x44444444

# Test automated overwrite without prompts
cargo run -- flash --chip STM32G431RB --elf-file data/franklyboot_nucleo_g431rb.elf --vendor-id 0x11111111 --product-id 0x22222222 --overwrite-identification

# Test automated keep identification without prompts
cargo run -- flash --chip STM32G431RB --elf-file data/franklyboot_nucleo_g431rb.elf --vendor-id 0x33333333 --product-id 0x44444444 --keep-identification

# Test automatic production mode (use timeout to stop)
timeout 30s cargo run -- auto --chip STM32G431RB --elf-file data/franklyboot_nucleo_g431rb.elf --vendor-id 0x12345678 --product-id 0x87654321 --verbose
```