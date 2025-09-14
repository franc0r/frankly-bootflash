mod cli;
mod device_ident;
mod elf_processor;
mod flasher;

mod test_utils;

use anyhow::Result;
use clap::Parser;
use std::io::{self, Write};

use cli::{Cli, Commands};
use device_ident::DeviceIdent;
use elf_processor::ElfProcessor;
use flasher::Flasher;
use test_utils::create_sample_elf_file;

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Flash {
            chip,
            elf_file,
            vendor_id,
            product_id,
            device_ident_variable,
            dry_run,
            verbose,
        } => {
            execute_flash_command(
                &chip,
                &elf_file,
                vendor_id,
                product_id,
                &device_ident_variable,
                dry_run,
                verbose,
            )?;
        }
        Commands::CreateSampleElf { output } => {
            println!("Creating sample ELF file for testing...");
            create_sample_elf_file(&output)?;
            println!("✅ Sample ELF file created: {}", output);
            println!("You can now test with:");
            println!(
                "  cargo run -- flash --chip STM32F103C8 --elf-file {} --vendor-id 0x12345678 --product-id 0x87654321 --dry-run",
                output
            );
        }
    }

    Ok(())
}

fn execute_flash_command(
    chip: &str,
    elf_file: &str,
    vendor_id: u32,
    product_id: u32,
    device_ident_variable: &str,
    dry_run: bool,
    verbose: bool,
) -> Result<()> {
    if verbose {
        println!("Frankly Bootflash Tool");
        println!("======================");
        if dry_run {
            println!("🧪 DRY-RUN MODE: No actual flashing will be performed");
            println!();
        }
        println!("Target chip: {}", chip);
        println!("ELF file: {}", elf_file);
        println!("Vendor ID: 0x{:08X}", vendor_id);
        println!("Product ID: 0x{:08X}", product_id);
        println!("Device ident variable: {}", device_ident_variable);
        println!();
    } else {
        if dry_run {
            print!("🧪 DRY-RUN: ");
        }
        println!("Flashing {} to {} (Vendor: 0x{:08X}, Product: 0x{:08X})",
                 elf_file, chip, vendor_id, product_id);
    }

    // Step 1: Load and analyze the ELF file
    if verbose { println!("Step 1: Loading ELF file..."); }
    let mut elf_processor = ElfProcessor::load_from_file(elf_file)?;
    if verbose {
        elf_processor.print_info();
        println!();
    }

    // Step 2: Check if device identification is already present
    if verbose { println!("Step 2: Checking existing device identification..."); }
    if let Some(existing_ident) = elf_processor.read_device_ident(device_ident_variable)? {
        if existing_ident.is_programmed() {
            if verbose {
                println!("Existing device identification found:");
                println!("{}", existing_ident);
                println!();
            } else {
                println!("⚠️  Device already programmed (Vendor: 0x{:08X}, Product: 0x{:08X})",
                        existing_ident.vendor_id, existing_ident.product_id);
            }

            if !prompt_user_confirmation("Device identification is already present. Overwrite?")? {
                println!("Operation cancelled by user.");
                return Ok(());
            }
        } else if verbose {
            println!("Device identification section found but not programmed (all 0xFFFFFFFF)");
        }
    } else {
        println!("⚠️  No device identification section found - this may cause issues!");
    }
    if verbose { println!(); }

    // Step 3: Create new device identification
    if verbose { println!("Step 3: Creating new device identification..."); }
    let new_device_ident = DeviceIdent::new(vendor_id, product_id);
    if verbose {
        println!("New device identification:");
        println!("{}", new_device_ident);
        println!();
    }

    // Step 4: Modify the ELF file
    if verbose { println!("Step 4: Modifying ELF file..."); }
    elf_processor.modify_device_ident(device_ident_variable, &new_device_ident)?;
    if verbose { println!(); }

    if dry_run {
        // Steps 5-8: Simulate hardware operations
        if verbose {
            println!("Step 5: [DRY-RUN] Simulating connection to target chip...");
            println!("✓ Would connect to target: {}", chip);
            println!("✓ Target information would be retrieved");
            println!();

            println!("Step 6: [DRY-RUN] Simulating flash operation...");
            println!(
                "✓ Would flash {} bytes to target",
                elf_processor.get_data().len()
            );
            println!("✓ Flash operation simulation completed");
            println!();

            println!("Step 7: [DRY-RUN] Simulating target reset...");
            println!("✓ Target would be reset");
            println!();

            println!("Step 8: [DRY-RUN] Simulating cleanup...");
            println!("✓ Connection would be closed");
            println!();

            println!("🧪 DRY-RUN COMPLETED SUCCESSFULLY!");
            println!("📋 Summary of operations that would be performed:");
            println!("  • ELF file parsed and modified successfully");
            println!("  • Device identification updated with:");
            println!("    - Vendor ID: 0x{:08X}", vendor_id);
            println!("    - Product ID: 0x{:08X}", product_id);
            println!(
                "    - Production Date: {}",
                new_device_ident.production_date_string()
            );
            println!(
                "  • {} bytes would be flashed to {}",
                elf_processor.get_data().len(),
                chip
            );
            println!();
            println!("To perform actual flashing, run the same command without --dry-run");
        } else {
            println!("✅ Dry-run completed successfully - {} bytes ready for flashing", elf_processor.get_data().len());
        }
    } else {
        // Steps 5-8: Real hardware operations
        if verbose { println!("Step 5: Connecting to target chip..."); }
        let mut flasher = Flasher::connect(chip)?;
        if verbose {
            println!("{}", flasher.get_target_info());
            println!();
        }

        if verbose {
            println!("Step 6: Flashing modified bootloader...");
        } else {
            println!("Programming {} bytes...", elf_processor.get_data().len());
        }
        flasher.flash_elf_data(elf_processor.get_data())?;
        if verbose { println!(); }

        // Step 7: Reset target
        if verbose { println!("Step 7: Resetting target..."); }
        flasher.reset_target()?;
        if verbose { println!(); }

        // Step 8: Clean up
        flasher.detach()?;

        if verbose {
            println!("✅ Bootloader flashing completed successfully!");
            println!(
                "The device is now ready to receive firmware updates via the Frankly update tool."
            );
        } else {
            println!("✅ Programming completed successfully");
        }
    }

    Ok(())
}

fn prompt_user_confirmation(message: &str) -> Result<bool> {
    print!("{} (y/N): ", message);
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    let input = input.trim().to_lowercase();
    Ok(input == "y" || input == "yes")
}
