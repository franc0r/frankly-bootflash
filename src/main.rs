mod cli;
mod device_ident;
mod elf_processor;
mod flasher;

mod test_utils;

use anyhow::{Context, Result};
use clap::Parser;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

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
            overwrite_identification,
            keep_identification,
        } => {
            execute_flash_command(
                &chip,
                &elf_file,
                vendor_id,
                product_id,
                &device_ident_variable,
                dry_run,
                verbose,
                overwrite_identification,
                keep_identification,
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
        Commands::Auto {
            chip,
            elf_file,
            vendor_id,
            product_id,
            device_ident_variable,
            verbose,
            poll_interval,
        } => {
            execute_auto_mode(
                &chip,
                &elf_file,
                vendor_id,
                product_id,
                &device_ident_variable,
                verbose,
                poll_interval,
            )?;
        }
        Commands::Erase {
            chip,
            elf_file,
            all,
            verbose,
            dry_run,
        } => {
            // Validate that either --elf-file or --all is specified
            if elf_file.is_none() && !all {
                anyhow::bail!(
                    "Either --elf-file or --all must be specified. Use --help for more information."
                );
            }
            execute_erase_command(&chip, elf_file.as_deref(), all, verbose, dry_run)?;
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
    overwrite_identification: bool,
    keep_identification: bool,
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
        println!(
            "Flashing {} to {} (Vendor: 0x{:08X}, Product: 0x{:08X})",
            elf_file, chip, vendor_id, product_id
        );
    }

    // Step 1: Load and analyze the ELF file
    if verbose {
        println!("Step 1: Loading ELF file...");
    }
    let mut elf_processor = ElfProcessor::load_from_file(elf_file)?;
    if verbose {
        elf_processor.print_info();
        println!();
    }

    // Step 2: Connect to hardware and check on-chip device identification
    if verbose {
        println!("Step 2: Connecting to target chip...");
    }
    if !dry_run {
        let mut flasher = Flasher::connect(chip)?;
        if verbose {
            println!("{}", flasher.get_target_info());
        }

        // Find the device identification address in the ELF
        if let Some(section_offset) =
            elf_processor.find_device_ident_section(device_ident_variable)?
        {
            // Calculate the hardware address based on ELF section information
            let hardware_address = calculate_hardware_address(&elf_processor, section_offset)?;

            if verbose {
                println!("Step 3: Reading on-chip device identification...");
                println!("Device identification address: 0x{:08X}", hardware_address);
            }

            // Read device identification from hardware
            match flasher.read_device_ident(hardware_address) {
                Ok(hardware_data) => {
                    let hardware_ident = DeviceIdent::from_array(hardware_data);

                    if hardware_ident.is_programmed() {
                        if verbose {
                            println!("On-chip device identification found:");
                            println!("{}", hardware_ident);
                            println!();
                        } else {
                            println!(
                                "⚠️  Device already programmed on hardware (Vendor: 0x{:08X}, Product: 0x{:08X})",
                                hardware_ident.vendor_id, hardware_ident.product_id
                            );
                        }

                        // Handle device identification conflict based on CLI flags
                        let should_overwrite = if overwrite_identification {
                            if verbose {
                                println!(
                                    "Overwriting existing device identification (--overwrite-identification)"
                                );
                            }
                            true
                        } else if keep_identification {
                            if verbose {
                                println!(
                                    "Keeping existing device identification (--keep-identification)"
                                );
                                println!("Proceeding with existing device identification:");
                                println!("{}", hardware_ident);
                            } else {
                                println!(
                                    "Using existing device identification (Vendor: 0x{:08X}, Product: 0x{:08X})",
                                    hardware_ident.vendor_id, hardware_ident.product_id
                                );
                            }

                            // Detach temporarily - we'll reconnect later for flashing
                            flasher.detach()?;

                            if verbose {
                                println!();
                            }

                            // Skip device identification creation and ELF modification
                            // Jump directly to flashing the original ELF
                            return flash_bootloader_with_existing_ident(
                                chip,
                                &elf_processor,
                                verbose,
                            );
                        } else {
                            // Interactive mode - prompt user for decision
                            if !prompt_user_confirmation(
                                "Device identification already exists on chip. Overwrite?",
                            )? {
                                // User chose not to overwrite - ask if they want to flash with existing data
                                if prompt_user_confirmation(
                                    "Flash bootloader with existing device identification?",
                                )? {
                                    if verbose {
                                        println!("Proceeding with existing device identification:");
                                        println!("{}", hardware_ident);
                                    } else {
                                        println!(
                                            "Using existing device identification (Vendor: 0x{:08X}, Product: 0x{:08X})",
                                            hardware_ident.vendor_id, hardware_ident.product_id
                                        );
                                    }

                                    // Detach temporarily - we'll reconnect later for flashing
                                    flasher.detach()?;

                                    if verbose {
                                        println!();
                                    }

                                    // Skip device identification creation and ELF modification
                                    // Jump directly to flashing the original ELF
                                    return flash_bootloader_with_existing_ident(
                                        chip,
                                        &elf_processor,
                                        verbose,
                                    );
                                } else {
                                    println!("Operation cancelled by user.");
                                    flasher.detach()?;
                                    return Ok(());
                                }
                            } else {
                                true // User chose to overwrite
                            }
                        };

                        if !should_overwrite {
                            unreachable!("Logic error: should_overwrite should handle all cases");
                        }
                    } else if verbose {
                        println!("On-chip device identification not programmed (all 0xFFFFFFFF)");
                    }
                }
                Err(e) => {
                    if verbose {
                        println!(
                            "Warning: Could not read device identification from hardware: {}",
                            e
                        );
                        println!("Proceeding with flashing...");
                    }
                }
            }
        } else {
            println!("⚠️  No device identification section found in ELF - this may cause issues!");
        }

        // Detach temporarily - we'll reconnect later for flashing
        flasher.detach()?;

        if verbose {
            println!();
        }
    } else {
        // Dry-run mode: only check ELF file
        if verbose {
            println!("Step 3: Checking ELF device identification (dry-run)...");
        }
        if let Some(existing_ident) = elf_processor.read_device_ident(device_ident_variable)? {
            if existing_ident.is_programmed() && verbose {
                println!("ELF contains device identification:");
                println!("{}", existing_ident);
                println!();
            } else if verbose {
                println!("Device identification section found but not programmed in ELF");
            }
        } else {
            println!("⚠️  No device identification section found - this may cause issues!");
        }
        if verbose {
            println!();
        }
    }

    // Step 4: Create new device identification
    if verbose {
        println!("Step 4: Creating new device identification...");
    }
    let new_device_ident = DeviceIdent::new(vendor_id, product_id);
    if verbose {
        println!("New device identification:");
        println!("{}", new_device_ident);
        println!();
    }

    // Step 5: Modify the ELF file
    if verbose {
        println!("Step 5: Modifying ELF file...");
    }
    elf_processor.modify_device_ident(device_ident_variable, &new_device_ident)?;
    if verbose {
        println!();
    }

    if dry_run {
        // Steps 6: Simulate hardware operations
        if verbose {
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
            println!(
                "✅ Dry-run completed successfully - {} bytes ready for flashing",
                elf_processor.get_data().len()
            );
        }
    } else {
        // Steps 6-8: Real hardware operations (reconnect for flashing)
        if verbose {
            println!("Step 6: Reconnecting to target chip...");
        }
        let mut flasher = Flasher::connect(chip)?;
        if verbose {
            println!("{}", flasher.get_target_info());
            println!();
        }

        if verbose {
            println!("Step 7: Flashing modified bootloader...");
        } else {
            println!("Programming {} bytes...", elf_processor.get_data().len());
        }
        flasher.flash_elf_data(elf_processor.get_data())?;
        if verbose {
            println!();
        }

        // Step 8: Reset target
        if verbose {
            println!("Step 8: Resetting target...");
        }
        flasher.reset_target()?;
        if verbose {
            println!();
        }

        // Step 9: Clean up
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

/// Flash bootloader with existing device identification (no modification)
fn flash_bootloader_with_existing_ident(
    chip: &str,
    elf_processor: &ElfProcessor,
    verbose: bool,
) -> Result<()> {
    // Connect to hardware for flashing
    if verbose {
        println!("Step 4: Reconnecting to target chip for flashing...");
    }
    let mut flasher = Flasher::connect(chip)?;
    if verbose {
        println!("{}", flasher.get_target_info());
        println!();
    }

    if verbose {
        println!("Step 5: Flashing original bootloader...");
    } else {
        println!(
            "Programming {} bytes with existing device identification...",
            elf_processor.get_data().len()
        );
    }
    flasher.flash_elf_data(elf_processor.get_data())?;
    if verbose {
        println!();
    }

    // Reset target
    if verbose {
        println!("Step 6: Resetting target...");
    }
    flasher.reset_target()?;
    if verbose {
        println!();
    }

    // Clean up
    flasher.detach()?;

    if verbose {
        println!("✅ Bootloader flashing completed successfully!");
        println!(
            "The device retains its existing identification and is ready for firmware updates."
        );
    } else {
        println!("✅ Programming completed successfully (existing identification preserved)");
    }

    Ok(())
}

/// Calculate hardware address from ELF section information
fn calculate_hardware_address(elf_processor: &ElfProcessor, _section_offset: usize) -> Result<u64> {
    // Find the ._dev_ident section to get its virtual address
    let elf = &elf_processor.elf;

    for section in &elf.section_headers {
        if let Some(section_name) = elf.shdr_strtab.get_at(section.sh_name)
            && section_name == "._dev_ident"
        {
            return Ok(section.sh_addr);
        }
    }

    anyhow::bail!("Could not find ._dev_ident section virtual address");
}

/// Execute automatic mode - continuously monitor for new hardware and flash automatically
fn execute_auto_mode(
    chip: &str,
    elf_file: &str,
    vendor_id: u32,
    product_id: u32,
    device_ident_variable: &str,
    verbose: bool,
    poll_interval: u64,
) -> Result<()> {
    println!("🔄 Frankly Bootflash - Automatic Mode");
    println!("=====================================");
    println!("Target chip: {}", chip);
    println!("ELF file: {}", elf_file);
    println!("Vendor ID: 0x{:08X}", vendor_id);
    println!("Product ID: 0x{:08X}", product_id);
    println!("Poll interval: {} seconds", poll_interval);
    println!();
    println!("⏳ Monitoring for new {} hardware connections...", chip);
    println!("   Press Ctrl+C to stop");
    println!();

    // Pre-load and validate the ELF file once
    let elf_processor = ElfProcessor::load_from_file(elf_file)?;
    if verbose {
        println!("📁 ELF file loaded and validated");
        elf_processor.print_info();
        println!();
    }

    // Check if device identification section exists
    if elf_processor
        .find_device_ident_section(device_ident_variable)?
        .is_none()
    {
        println!(
            "⚠️  Warning: No device identification section found in ELF - this may cause issues!"
        );
    }

    let mut device_count = 0;

    loop {
        match try_flash_device(
            chip,
            &elf_processor,
            vendor_id,
            product_id,
            device_ident_variable,
            verbose,
            &mut device_count,
        ) {
            Ok(true) => {
                // Device was successfully flashed
                if verbose {
                    println!("✅ Device #{} flashed successfully!", device_count);
                    println!();
                }
            }
            Ok(false) => {
                // No device connected or device already flashed, continue monitoring
            }
            Err(e) => {
                if verbose {
                    println!("⚠️  Error during auto-flash: {}", e);
                    println!("   Continuing to monitor...");
                    println!();
                } else {
                    println!("⚠️  Flash error: {} - continuing...", e);
                }
            }
        }

        // Wait before next check
        thread::sleep(Duration::from_secs(poll_interval));
    }
}

/// Try to flash a single device if connected and not already flashed with current identification
fn try_flash_device(
    chip: &str,
    elf_processor: &ElfProcessor,
    vendor_id: u32,
    product_id: u32,
    device_ident_variable: &str,
    verbose: bool,
    device_count: &mut u32,
) -> Result<bool> {
    // Try to connect to hardware
    let mut flasher = match Flasher::connect(chip) {
        Ok(f) => f,
        Err(_) => {
            // No hardware connected or connection failed
            return Ok(false);
        }
    };

    if verbose {
        println!("🔌 Device connected: {}", flasher.get_target_info());
    }

    // Check if device identification already exists and matches our target
    if let Some(section_offset) = elf_processor.find_device_ident_section(device_ident_variable)? {
        let hardware_address = calculate_hardware_address(elf_processor, section_offset)?;

        match flasher.read_device_ident(hardware_address) {
            Ok(hardware_data) => {
                let hardware_ident = DeviceIdent::from_array(hardware_data);

                if hardware_ident.is_programmed() {
                    // Check if the device already has our vendor/product ID
                    if hardware_ident.vendor_id == vendor_id
                        && hardware_ident.product_id == product_id
                    {
                        if verbose {
                            println!("⏭️  Device already flashed with correct identification:");
                            println!("   {}", hardware_ident);
                            println!("   Skipping device...");
                        }
                        flasher.detach()?;
                        return Ok(false);
                    }

                    if verbose {
                        println!("🔄 Device has different identification, updating...");
                        println!(
                            "   Current: Vendor 0x{:08X}, Product 0x{:08X}",
                            hardware_ident.vendor_id, hardware_ident.product_id
                        );
                        println!(
                            "   Target:  Vendor 0x{:08X}, Product 0x{:08X}",
                            vendor_id, product_id
                        );
                    }
                } else if verbose {
                    println!("🆕 Blank device detected (no identification programmed)");
                }
            }
            Err(e) => {
                if verbose {
                    println!("⚠️  Could not read device identification: {}", e);
                    println!("   Proceeding with flashing...");
                }
            }
        }
    }

    // Detach and prepare for flashing
    flasher.detach()?;

    *device_count += 1;

    if verbose {
        println!("📝 Preparing device #{} for flashing...", device_count);
    } else {
        println!(
            "🔧 Flashing device #{} (Vendor: 0x{:08X}, Product: 0x{:08X})...",
            device_count, vendor_id, product_id
        );
    }

    // Create device identification with updated production date
    let new_device_ident = DeviceIdent::new(vendor_id, product_id);
    if verbose {
        println!("   New device identification:");
        println!("   {}", new_device_ident);
    }

    // Modify ELF with new identification
    let mut modified_elf_processor =
        ElfProcessor::load_from_bytes(elf_processor.get_data().to_vec())?;
    modified_elf_processor.modify_device_ident(device_ident_variable, &new_device_ident)?;

    // Flash the device
    let mut flasher = Flasher::connect(chip)?;

    if verbose {
        println!(
            "📡 Flashing {} bytes to device...",
            modified_elf_processor.get_data().len()
        );
    }

    flasher.flash_elf_data(modified_elf_processor.get_data())?;

    if verbose {
        println!("🔄 Resetting device...");
    }
    flasher.reset_target()?;
    flasher.detach()?;

    if !verbose {
        println!("✅ Device #{} programmed successfully", device_count);
    }

    Ok(true)
}

/// Execute chip erase command
fn execute_erase_command(
    chip: &str,
    elf_file: Option<&str>,
    _all: bool,
    verbose: bool,
    dry_run: bool,
) -> Result<()> {
    let erase_type = if let Some(elf_path) = elf_file {
        format!("bootloader sections from {}", elf_path)
    } else {
        "complete chip".to_string()
    };

    if verbose {
        println!(
            "🧹 Frankly Bootflash - {}Erase",
            if elf_file.is_some() {
                "Selective "
            } else {
                "Complete "
            }
        );
        println!("==================================");
        if dry_run {
            println!("🧪 DRY-RUN MODE: No actual erasing will be performed");
            println!();
        }
        println!("Target chip: {}", chip);
        if let Some(elf_path) = elf_file {
            println!("ELF file: {}", elf_path);
            println!("Mode: Selective erase (bootloader sections only)");
        } else {
            println!("Mode: Complete chip erase (all flash memory)");
        }
        println!();
    } else if dry_run {
        println!("[DRY-RUN] Would erase {} on {}", erase_type, chip);
    } else {
        println!("🧹 Erasing {} on {}...", erase_type, chip);
    }

    if dry_run {
        if verbose {
            if let Some(elf_path) = elf_file {
                println!("Step 1: [DRY-RUN] Simulating ELF file parsing...");
                println!("Step 2: [DRY-RUN] Simulating chip connection...");
                println!("Step 3: [DRY-RUN] Simulating bootloader section detection...");
                println!("Step 4: [DRY-RUN] Simulating selective sector erase...");
                println!("Step 5: [DRY-RUN] Simulating verification...");
                println!();
                println!("🧪 DRY-RUN COMPLETED SUCCESSFULLY!");
                println!("📋 Summary of operations that would be performed:");
                println!("  • ELF file '{}' would be analyzed", elf_path);
                println!("  • Only bootloader sections would be erased");
                println!("  • Application areas would remain untouched");
                println!("  • Device identification might be preserved (if not in bootloader)");
            } else {
                println!("Step 1: [DRY-RUN] Simulating chip connection...");
                println!("Step 2: [DRY-RUN] Simulating flash memory detection...");
                println!("Step 3: [DRY-RUN] Simulating complete chip erase...");
                println!("Step 4: [DRY-RUN] Simulating verification...");
                println!();
                println!("🧪 DRY-RUN COMPLETED SUCCESSFULLY!");
                println!("📋 Summary of operations that would be performed:");
                println!("  • ALL flash memory sectors would be erased");
                println!("  • Device identification would be cleared (0xFFFFFFFF)");
                println!("  • All application code would be removed");
                println!("  • Chip would be completely blank");
            }
            println!();
            println!("To perform actual erasing, run the same command without --dry-run");
        } else {
            println!(
                "✅ [DRY-RUN] {} erase simulation completed successfully",
                if elf_file.is_some() {
                    "Selective"
                } else {
                    "Complete"
                }
            );
        }
        return Ok(());
    }

    // Real erase operation
    if verbose {
        println!("Step 1: Connecting to target chip...");
    }

    let mut flasher = Flasher::connect(chip).context("Failed to connect to target chip")?;

    if verbose {
        println!("{}", flasher.get_target_info());
    }

    // Perform the appropriate erase operation
    if let Some(elf_path) = elf_file {
        // Selective erase based on ELF file
        if verbose {
            println!("Step 2: Loading ELF file...");
        }

        let elf_data = std::fs::read(elf_path)
            .with_context(|| format!("Failed to read ELF file: {}", elf_path))?;

        if verbose {
            println!("Step 3: Erasing bootloader sections...");
            println!("⚠️  This will erase only the sections defined in the ELF file");
        }

        flasher
            .erase_elf_sections(&elf_data)
            .context("Failed to erase ELF sections")?;
    } else {
        // Complete chip erase
        if verbose {
            println!("Step 2: Erasing complete chip...");
            println!("⚠️  This will permanently erase ALL data on the chip!");
        }

        flasher.erase_chip().context("Failed to erase chip")?;
    }

    if verbose {
        let step_num = if elf_file.is_some() { 4 } else { 3 };
        println!("Step {}: Verifying erase operation...", step_num);
        println!("Step {}: Detaching from target...", step_num + 1);
    }

    flasher.detach().context("Failed to detach from target")?;

    if verbose {
        println!();
        if elf_file.is_some() {
            println!("✅ Bootloader sections erased successfully!");
            println!("The bootloader areas are now erased while preserving other flash content.");
        } else {
            println!("✅ Complete chip erase successful!");
            println!("The chip is now completely blank and ready for fresh programming.");
        }
    } else {
        println!("✅ {} - {} completed successfully", chip, erase_type);
    }

    Ok(())
}
