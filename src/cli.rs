use clap::{Parser, Subcommand};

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

        /// 32-bit unsigned vendor ID
        #[arg(long)]
        vendor_id: u32,

        /// 32-bit unsigned product ID
        #[arg(long)]
        product_id: u32,

        /// Device identification variable name
        #[arg(long, default_value = "__DEVICE_IDENT__")]
        device_ident_variable: String,

        /// Dry-run mode: perform all operations except actual flashing
        #[arg(long)]
        dry_run: bool,
    },
    CreateSampleElf {
        /// Output path for the sample ELF file
        #[arg(long, value_name = "FILE")]
        output: String,
    },
}
