# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Rust project called `frankly-bootflash`, part of the Frankly Bootloader system. It's a minimal Rust application currently containing only a basic "Hello, world!" program.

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

## Project Structure

- `src/main.rs` - Main entry point with a simple println! statement
- `Cargo.toml` - Project configuration with Rust 2024 edition
- No dependencies are currently defined

## Architecture Notes

This appears to be an early-stage Rust project with minimal functionality. The codebase is extremely simple at this point, containing only a basic main function that prints "Hello, world!".

Based on the project name and location within a "Frankly-Bootloader" directory structure, this tool is likely intended to be part of a bootloader flashing utility, but the actual bootloader functionality has not yet been implemented.