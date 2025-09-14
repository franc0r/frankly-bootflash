use anyhow::{Context, Result};
use probe_rs::flashing::DownloadOptions;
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
        println!("Searching for connected probes...");

        // Get list of all connected debug probes
        let lister = Lister::new();
        let probes = lister.list_all();

        if probes.is_empty() {
            anyhow::bail!("No debug probes found. Please connect a debug probe and try again.");
        }

        println!("Found {} debug probe(s)", probes.len());

        // Use the first available probe
        let probe = probes[0].open().context("Failed to open debug probe")?;

        println!("Opened debug probe: {}", probes[0].identifier);

        // Attach to the target chip
        println!("Connecting to target chip: {}", chip_name);
        let session = probe
            .attach(chip_name, Permissions::default())
            .with_context(|| format!("Failed to attach to target chip: {}", chip_name))?;

        println!("Successfully connected to target: {}", chip_name);

        Ok(Self { session })
    }

    /// Flash ELF data to the connected target
    pub fn flash_elf_data(&mut self, elf_data: &[u8]) -> Result<()> {
        println!("Starting flash operation...");

        // Create a temporary file for the ELF data since probe-rs typically works with files
        let temp_file =
            tempfile::NamedTempFile::new().context("Failed to create temporary file")?;

        fs::write(temp_file.path(), elf_data)
            .context("Failed to write ELF data to temporary file")?;

        self.flash_elf_file(temp_file.path())
    }

    /// Flash ELF file to the connected target
    pub fn flash_elf_file<P: AsRef<Path>>(&mut self, elf_path: P) -> Result<()> {
        println!("Flashing ELF file: {}", elf_path.as_ref().display());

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

        println!("Flash operation completed successfully!");
        Ok(())
    }

    /// Reset the target after flashing
    pub fn reset_target(&mut self) -> Result<()> {
        println!("Resetting target...");

        let mut core = self.session.core(0).context("Failed to get core handle")?;

        core.reset().context("Failed to reset target")?;

        println!("Target reset successfully!");
        Ok(())
    }

    /// Read memory from target to verify device identification
    #[allow(dead_code)]
    pub fn read_device_ident(&mut self, address: u64) -> Result<[u32; 4]> {
        println!(
            "Reading device identification from address: 0x{:08x}",
            address
        );

        let mut core = self.session.core(0).context("Failed to get core handle")?;

        let mut buffer = [0u8; 16]; // 4 * u32 = 16 bytes
        core.read(address, &mut buffer)
            .context("Failed to read device identification from target")?;

        // Convert bytes to u32 array (assuming little-endian)
        let mut data = [0u32; 4];
        for (i, chunk) in buffer.chunks_exact(4).enumerate() {
            data[i] = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        }

        println!("Read device identification: {:08x?}", data);
        Ok(data)
    }

    /// Get target information
    pub fn get_target_info(&self) -> String {
        format!("Target: {}", self.session.target().name)
    }

    /// Detach from target and clean up resources
    pub fn detach(self) -> Result<()> {
        println!("Detaching from target...");
        // The session will be automatically dropped, cleaning up resources
        Ok(())
    }
}

impl Drop for Flasher {
    fn drop(&mut self) {
        // Ensure clean disconnection
        println!("Cleaning up probe-rs session...");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flasher_creation() {
        // This test would require actual hardware, so we'll just test the structure
        // In a real scenario, you'd use mock objects or hardware-in-the-loop testing

        // Test that we can attempt to connect (this will fail without hardware)
        let result = Flasher::connect("STM32F103C8");

        // We expect this to fail in a test environment without hardware
        assert!(result.is_err());
    }
}
