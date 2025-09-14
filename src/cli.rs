use clap::{Parser, Subcommand};
use std::num::ParseIntError;

/// Parse a u32 value that can be decimal or hexadecimal (with 0x prefix)
pub fn parse_u32(s: &str) -> Result<u32, ParseIntError> {
    if s.starts_with("0x") || s.starts_with("0X") {
        // Parse as hexadecimal
        u32::from_str_radix(&s[2..], 16)
    } else {
        // Parse as decimal
        s.parse::<u32>()
    }
}

#[derive(Parser)]
#[command(name = "frankly-bootflash")]
#[command(about = "Flash the Francor Frankly-Bootloader to microcontrollers")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Flash {
        /// Target chip name for probe-rs
        #[arg(long)]
        chip: String,

        /// ELF file containing the bootloader
        #[arg(long, value_name = "FILE")]
        elf_file: String,

        /// 32-bit unsigned vendor ID (decimal or hex with 0x prefix)
        #[arg(long, value_parser = parse_u32)]
        vendor_id: u32,

        /// 32-bit unsigned product ID (decimal or hex with 0x prefix)
        #[arg(long, value_parser = parse_u32)]
        product_id: u32,

        /// Device identification variable name
        #[arg(long, default_value = "__DEVICE_IDENT__")]
        device_ident_variable: String,

        /// Dry-run mode: perform all operations except actual flashing
        #[arg(long)]
        dry_run: bool,

        /// Enable verbose output with detailed progress information
        #[arg(short, long)]
        verbose: bool,

        /// Automatically overwrite existing device identification without prompting
        #[arg(long, conflicts_with = "keep_identification")]
        overwrite_identification: bool,

        /// Keep existing device identification and flash bootloader unchanged without prompting
        #[arg(long, conflicts_with = "overwrite_identification")]
        keep_identification: bool,
    },
    CreateSampleElf {
        /// Output path for the sample ELF file
        #[arg(long, value_name = "FILE")]
        output: String,
    },
    Auto {
        /// Target chip name for probe-rs
        #[arg(long)]
        chip: String,

        /// ELF file containing the bootloader
        #[arg(long, value_name = "FILE")]
        elf_file: String,

        /// 32-bit unsigned vendor ID (decimal or hex with 0x prefix)
        #[arg(long, value_parser = parse_u32)]
        vendor_id: u32,

        /// 32-bit unsigned product ID (decimal or hex with 0x prefix)
        #[arg(long, value_parser = parse_u32)]
        product_id: u32,

        /// Device identification variable name
        #[arg(long, default_value = "__DEVICE_IDENT__")]
        device_ident_variable: String,

        /// Enable verbose output with detailed progress information
        #[arg(short, long)]
        verbose: bool,

        /// Poll interval in seconds for checking new hardware connections
        #[arg(long, default_value = "2")]
        poll_interval: u64,
    },
    Erase {
        /// Target chip name for probe-rs
        #[arg(long)]
        chip: String,

        /// ELF file to determine bootloader section to erase (mutually exclusive with --all)
        #[arg(long, value_name = "FILE", conflicts_with = "all")]
        elf_file: Option<String>,

        /// Erase all flash memory on the chip (mutually exclusive with --elf-file)
        #[arg(long, conflicts_with = "elf_file")]
        all: bool,

        /// Enable verbose output with detailed progress information
        #[arg(short, long)]
        verbose: bool,

        /// Dry-run mode: show what would be erased without actually erasing
        #[arg(long)]
        dry_run: bool,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_decimal_values() {
        assert_eq!(parse_u32("0").unwrap(), 0);
        assert_eq!(parse_u32("123").unwrap(), 123);
        assert_eq!(parse_u32("305419896").unwrap(), 305419896);
        assert_eq!(parse_u32("4294967295").unwrap(), 4294967295); // u32::MAX
    }

    #[test]
    fn test_parse_hex_values() {
        assert_eq!(parse_u32("0x0").unwrap(), 0);
        assert_eq!(parse_u32("0x7B").unwrap(), 123);
        assert_eq!(parse_u32("0x12345678").unwrap(), 0x12345678);
        assert_eq!(parse_u32("0x87654321").unwrap(), 0x87654321);
        assert_eq!(parse_u32("0xFFFFFFFF").unwrap(), 0xFFFFFFFF); // u32::MAX
    }

    #[test]
    fn test_parse_hex_values_uppercase() {
        assert_eq!(parse_u32("0X0").unwrap(), 0);
        assert_eq!(parse_u32("0X12345678").unwrap(), 0x12345678);
        assert_eq!(parse_u32("0XFFFFFFFF").unwrap(), 0xFFFFFFFF);
    }

    #[test]
    fn test_parse_hex_mixed_case() {
        assert_eq!(parse_u32("0xaBcDeF").unwrap(), 0xABCDEF);
        assert_eq!(parse_u32("0XaBcDeF").unwrap(), 0xABCDEF);
    }

    #[test]
    fn test_parse_invalid_decimal() {
        assert!(parse_u32("").is_err());
        assert!(parse_u32("abc").is_err());
        assert!(parse_u32("123abc").is_err());
        assert!(parse_u32("4294967296").is_err()); // u32::MAX + 1
        assert!(parse_u32("-1").is_err());
    }

    #[test]
    fn test_parse_invalid_hex() {
        assert!(parse_u32("0x").is_err());
        assert!(parse_u32("0xG").is_err());
        assert!(parse_u32("0x123G").is_err());
        assert!(parse_u32("0x100000000").is_err()); // u32::MAX + 1 in hex
    }

    #[test]
    fn test_32bit_range_validation() {
        // Test that values beyond 32-bit range are rejected
        assert!(parse_u32("4294967296").is_err()); // 2^32
        assert!(parse_u32("0x100000000").is_err()); // 2^32 in hex

        // Test that maximum 32-bit values are accepted
        assert_eq!(parse_u32("4294967295").unwrap(), u32::MAX);
        assert_eq!(parse_u32("0xFFFFFFFF").unwrap(), u32::MAX);
    }
}
