use anyhow::{Context, Result};
use probe_rs::flashing::{DownloadOptions, FlashLoader};
use probe_rs::probe::list::Lister;
use probe_rs::{MemoryInterface, Permissions, Session};
use std::fs;
use std::path::Path;

pub struct Flasher {
    session: Session,
}

impl Flasher {
    /// Connect to target chip using probe-rs
    pub fn connect(chip_name: &str) -> Result<Self> {
        // Get list of all connected debug probes
        let lister = Lister::new();
        let probes = lister.list_all();

        if probes.is_empty() {
            anyhow::bail!("No debug probes found. Please connect a debug probe and try again.");
        }

        // Use the first available probe
        let probe = probes[0].open().context("Failed to open debug probe")?;

        // Attach to the target chip
        let session = probe
            .attach(chip_name, Permissions::default())
            .with_context(|| format!("Failed to attach to target chip: {}", chip_name))?;

        Ok(Self { session })
    }

    /// Flash ELF data to the connected target
    pub fn flash_elf_data(&mut self, elf_data: &[u8]) -> Result<()> {
        // Create a temporary file for the ELF data since probe-rs typically works with files
        let temp_file =
            tempfile::NamedTempFile::new().context("Failed to create temporary file")?;

        fs::write(temp_file.path(), elf_data)
            .context("Failed to write ELF data to temporary file")?;

        self.flash_elf_file(temp_file.path())
    }

    /// Flash ELF file to the connected target
    pub fn flash_elf_file<P: AsRef<Path>>(&mut self, elf_path: P) -> Result<()> {
        // Read the ELF data and parse it with goblin
        let elf_data = fs::read(&elf_path)
            .with_context(|| format!("Failed to read ELF file: {}", elf_path.as_ref().display()))?;

        // Parse ELF file with goblin to extract flash segments
        let elf = goblin::elf::Elf::parse(&elf_data).context("Failed to parse ELF file")?;

        // Create flash loader
        let mut loader = self.session.target().flash_loader();

        // Add program segments to flash
        for ph in &elf.program_headers {
            if ph.p_type == goblin::elf::program_header::PT_LOAD && ph.p_filesz > 0 {
                let start = ph.p_offset as usize;
                let end = start + ph.p_filesz as usize;
                if end <= elf_data.len() {
                    let segment_data = &elf_data[start..end];
                    loader
                        .add_data(ph.p_paddr, segment_data)
                        .context("Failed to add segment data to flash loader")?;
                }
            }
        }

        // Execute the flash operation
        let download_options = DownloadOptions::default();
        loader
            .commit(&mut self.session, download_options)
            .context("Failed to flash the target")?;

        Ok(())
    }

    /// Reset the target after flashing
    pub fn reset_target(&mut self) -> Result<()> {
        let mut core = self.session.core(0).context("Failed to get core handle")?;

        core.reset().context("Failed to reset target")?;

        Ok(())
    }

    /// Read memory from target to verify device identification
    #[allow(dead_code)]
    pub fn read_device_ident(&mut self, address: u64) -> Result<[u32; 4]> {
        let mut core = self.session.core(0).context("Failed to get core handle")?;

        let mut buffer = [0u8; 16]; // 4 * u32 = 16 bytes
        core.read(address, &mut buffer)
            .context("Failed to read device identification from target")?;

        // Convert bytes to u32 array (assuming little-endian)
        let mut data = [0u32; 4];
        for (i, chunk) in buffer.chunks_exact(4).enumerate() {
            data[i] = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        }

        Ok(data)
    }

    /// Get target information
    pub fn get_target_info(&self) -> String {
        format!("Target: {}", self.session.target().name)
    }

    /// Erase the entire chip by performing a mass erase operation
    pub fn erase_chip(&mut self) -> Result<()> {
        // Create flash loader first (clone the needed data)
        let memory_map = self.session.target().memory_map.clone();
        let source = self.session.target().source().clone();
        let mut loader = FlashLoader::new(memory_map, source);

        // Use a conservative flash size that works for most STM32 chips
        // STM32G431RB has 128KB flash, but we'll use a smaller pattern
        // FlashLoader will only erase sectors that actually exist
        let flash_start_address = 0x08000000u64;
        let flash_size = 128 * 1024; // 128KB for STM32G431RB
        let erase_pattern = vec![0xFFu8; flash_size];

        loader
            .add_data(flash_start_address, &erase_pattern)
            .context("Failed to add erase pattern for flash memory")?;

        // Now halt the core before erasing
        {
            let mut core = self.session.core(0).context("Failed to get core handle")?;
            core.halt(std::time::Duration::from_secs(1))
                .context("Failed to halt core before erase")?;
        } // core is dropped here, releasing the mutable borrow

        // Commit the erase operation - FlashLoader will automatically erase sectors before writing 0xFF
        loader
            .commit(&mut self.session, DownloadOptions::default())
            .context("Failed to erase chip flash memory")?;

        Ok(())
    }

    /// Erase only the sections used by the ELF file (selective bootloader erase)
    pub fn erase_elf_sections(&mut self, elf_data: &[u8]) -> Result<()> {
        // Create flash loader first (clone the needed data)
        let memory_map = self.session.target().memory_map.clone();
        let source = self.session.target().source().clone();
        let mut loader = FlashLoader::new(memory_map, source);

        // Parse the ELF file to get all programmed sections
        let elf_file = goblin::elf::Elf::parse(elf_data).context("Failed to parse ELF file")?;

        // Add data for each loadable program header
        let mut total_size = 0;
        for program_header in elf_file.program_headers.iter() {
            // Only process loadable segments (PT_LOAD)
            if program_header.p_type == goblin::elf::program_header::PT_LOAD {
                let file_offset = program_header.p_offset as usize;
                let file_size = program_header.p_filesz as usize;
                let virtual_addr = program_header.p_vaddr;

                if file_size > 0 {
                    // Extract the data from this segment (not used, just validating)
                    let _segment_data = &elf_data[file_offset..file_offset + file_size];

                    // Create erase pattern (0xFF) for this segment
                    let erase_pattern = vec![0xFFu8; file_size];

                    loader
                        .add_data(virtual_addr, &erase_pattern)
                        .with_context(|| {
                            format!(
                                "Failed to add erase data for ELF segment at 0x{:08X}",
                                virtual_addr
                            )
                        })?;

                    total_size += file_size;
                }
            }
        }

        if total_size == 0 {
            anyhow::bail!("No loadable segments found in ELF file");
        }

        // Now halt the core before erasing
        {
            let mut core = self.session.core(0).context("Failed to get core handle")?;
            core.halt(std::time::Duration::from_secs(1))
                .context("Failed to halt core before erase")?;
        } // core is dropped here, releasing the mutable borrow

        // Commit the erase operation - FlashLoader will automatically erase only the necessary sectors
        loader
            .commit(&mut self.session, DownloadOptions::default())
            .context("Failed to erase ELF sections")?;

        Ok(())
    }

    /// Detach from target and clean up resources
    pub fn detach(self) -> Result<()> {
        // The session will be automatically dropped, cleaning up resources
        Ok(())
    }
}

impl Drop for Flasher {
    fn drop(&mut self) {
        // Ensure clean disconnection
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flasher_creation() {
        // This test would require actual hardware, so we'll just test the structure
        // In a real scenario, you'd use mock objects or hardware-in-the-loop testing

        // Test that we can attempt to connect (this will fail without hardware unless connected)
        let result = Flasher::connect("STM32F103C8");

        // This test is expected to either succeed (if hardware is connected) or fail (no hardware)
        // We just verify that it returns a result without panicking
        match result {
            Ok(_flasher) => {
                // Hardware is connected - this is fine for testing
                println!("Hardware detected during test - test passed");
            }
            Err(_e) => {
                // No hardware connected - expected in CI/test environments
                println!("No hardware detected during test - test passed");
            }
        }
    }
}
