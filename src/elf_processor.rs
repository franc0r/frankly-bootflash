use crate::device_ident::DeviceIdent;
use anyhow::{Context, Result};
use goblin::elf::Elf;
use std::fs;
use std::path::Path;

pub struct ElfProcessor {
    elf_data: Vec<u8>,
    elf: Elf<'static>,
}

impl ElfProcessor {
    /// Load ELF file from path
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let elf_data = fs::read(&path)
            .with_context(|| format!("Failed to read ELF file: {}", path.as_ref().display()))?;

        Self::load_from_bytes(elf_data)
    }

    /// Load ELF from byte vector
    pub fn load_from_bytes(elf_data: Vec<u8>) -> Result<Self> {
        // Safety: We're keeping the data alive for the lifetime of the struct
        let elf_data_ptr = Box::leak(elf_data.clone().into_boxed_slice());
        let elf = Elf::parse(elf_data_ptr).context("Failed to parse ELF file")?;

        Ok(Self { elf_data, elf })
    }

    /// Find the device identification section and variable
    pub fn find_device_ident_section(&self, _variable_name: &str) -> Result<Option<usize>> {
        // Find the ._dev_ident section
        let dev_ident_section = self.elf.section_headers.iter().find(|section| {
            if let Some(section_name) = self.elf.shdr_strtab.get_at(section.sh_name) {
                section_name == "._dev_ident"
            } else {
                false
            }
        });

        if let Some(section) = dev_ident_section {
            // For now, return the section offset - in a more complete implementation,
            // we would search for the specific symbol within the section
            println!(
                "Found ._dev_ident section at offset: 0x{:x}",
                section.sh_offset
            );
            Ok(Some(section.sh_offset as usize))
        } else {
            Ok(None)
        }
    }

    /// Read device identification data from ELF
    pub fn read_device_ident(&self, variable_name: &str) -> Result<Option<DeviceIdent>> {
        if let Some(offset) = self.find_device_ident_section(variable_name)? {
            if offset + 16 <= self.elf_data.len() {
                // Read 4 u32 values (16 bytes) from the section
                let mut data = [0u32; 4];
                for (i, chunk) in self.elf_data[offset..offset + 16]
                    .chunks_exact(4)
                    .enumerate()
                {
                    // Assume little-endian byte order for now
                    data[i] = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                }

                Ok(Some(DeviceIdent::from_array(data)))
            } else {
                anyhow::bail!("Device identification section too small");
            }
        } else {
            Ok(None)
        }
    }

    /// Modify device identification data in ELF
    pub fn modify_device_ident(
        &mut self,
        variable_name: &str,
        device_ident: &DeviceIdent,
    ) -> Result<()> {
        if let Some(offset) = self.find_device_ident_section(variable_name)? {
            if offset + 16 <= self.elf_data.len() {
                let data = device_ident.to_array();

                // Write 4 u32 values (16 bytes) to the section
                for (i, &value) in data.iter().enumerate() {
                    let bytes = value.to_le_bytes();
                    let start = offset + i * 4;
                    self.elf_data[start..start + 4].copy_from_slice(&bytes);
                }

                println!("Modified device identification data in ELF");
                Ok(())
            } else {
                anyhow::bail!("Device identification section too small for modification");
            }
        } else {
            anyhow::bail!("Could not find device identification section '._dev_ident'");
        }
    }

    /// Write modified ELF to file
    #[allow(dead_code)]
    pub fn write_to_file<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        fs::write(&path, &self.elf_data)
            .with_context(|| format!("Failed to write ELF file: {}", path.as_ref().display()))?;

        println!("Written modified ELF to: {}", path.as_ref().display());
        Ok(())
    }

    /// Get ELF data as bytes (for direct flashing)
    pub fn get_data(&self) -> &[u8] {
        &self.elf_data
    }

    /// Print ELF information for debugging
    pub fn print_info(&self) {
        println!("ELF Information:");
        println!("  Entry point: 0x{:x}", self.elf.entry);
        println!("  Machine: {:?}", self.elf.header.e_machine);
        println!("  Sections: {}", self.elf.section_headers.len());

        println!("  Section headers:");
        for (i, section) in self.elf.section_headers.iter().enumerate() {
            if let Some(name) = self.elf.shdr_strtab.get_at(section.sh_name) {
                println!(
                    "    [{}] {} (offset: 0x{:x}, size: 0x{:x})",
                    i, name, section.sh_offset, section.sh_size
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper function to create a minimal ELF-like structure for testing
    fn create_test_elf_data() -> Vec<u8> {
        // This is a simplified test - in reality, you'd need a proper ELF file
        // For now, we'll just create some dummy data
        vec![0x7f, 0x45, 0x4c, 0x46] // ELF magic number
    }

    #[test]
    fn test_elf_processor_creation() {
        let test_data = create_test_elf_data();
        // This test will likely fail with real ELF parsing, but demonstrates the structure
        let result = ElfProcessor::load_from_bytes(test_data);
        // We expect this to fail since our test data isn't a valid ELF
        assert!(result.is_err());
    }
}
