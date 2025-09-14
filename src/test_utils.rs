use anyhow::Result;
use std::fs;
use std::path::Path;

/// Creates a minimal ELF file with a device identification section for testing
pub fn create_sample_elf_file<P: AsRef<Path>>(path: P) -> Result<()> {
    // This is a minimal ELF file structure with the necessary components
    // for testing our bootloader flashing tool

    let mut elf_data = Vec::new();

    // ELF Header (64 bytes for 32-bit ELF)
    let header = vec![
        0x7f, 0x45, 0x4c, 0x46, // ELF magic number
        0x01, // 32-bit
        0x01, // Little-endian
        0x01, // ELF version
        0x00, // Generic ABI
        0x00, 0x00, 0x00, 0x00, // ABI version + padding
        0x00, 0x00, 0x00, 0x00, // More padding
        0x02, 0x00, // Executable file
        0x28, 0x00, // ARM architecture
        0x01, 0x00, 0x00, 0x00, // Version
        0x00, 0x80, 0x00, 0x08, // Entry point (0x08008000 - typical for STM32)
        0x34, 0x00, 0x00, 0x00, // Program header offset
        0x00, 0x00, 0x00, 0x00, // Section header offset (we'll fill this later)
        0x00, 0x00, 0x00, 0x00, // Flags
        0x34, 0x00, // ELF header size
        0x20, 0x00, // Program header entry size
        0x01, 0x00, // Number of program headers
        0x28, 0x00, // Section header entry size
        0x04, 0x00, // Number of section headers
        0x03, 0x00, // String table section index
    ];

    elf_data.extend_from_slice(&header);

    // Program Header (32 bytes)
    let program_header = vec![
        0x01, 0x00, 0x00, 0x00, // LOAD segment
        0x54, 0x00, 0x00, 0x00, // Offset in file (after headers)
        0x00, 0x80, 0x00, 0x08, // Virtual address
        0x00, 0x80, 0x00, 0x08, // Physical address
        0x20, 0x00, 0x00, 0x00, // File size (32 bytes of data + device ident)
        0x20, 0x00, 0x00, 0x00, // Memory size
        0x05, 0x00, 0x00, 0x00, // Readable + Executable
        0x04, 0x00, 0x00, 0x00, // Alignment
    ];

    elf_data.extend_from_slice(&program_header);

    // Dummy program data (16 bytes of simple ARM instructions)
    let program_data = vec![
        0x00, 0x80, 0x00, 0x08, // Initial stack pointer
        0x09, 0x80, 0x00, 0x08, // Reset vector
        0x01, 0x20, 0x70, 0x47, // Simple ARM thumb instruction (mov r0, #1; bx lr)
        0xfe, 0xe7, 0x00, 0x00, // Branch to self (infinite loop)
    ];

    // Device identification section (16 bytes - 4 x u32)
    let device_ident = vec![
        0xFF, 0xFF, 0xFF, 0xFF, // Vendor ID (uninitialized)
        0xFF, 0xFF, 0xFF, 0xFF, // Product ID (uninitialized)
        0xFF, 0xFF, 0xFF, 0xFF, // Production Date (uninitialized)
        0xFF, 0xFF, 0xFF, 0xFF, // Unused (uninitialized)
    ];

    elf_data.extend_from_slice(&program_data);
    elf_data.extend_from_slice(&device_ident);

    // Section Headers (we need to add these for a complete ELF)
    let section_header_offset = elf_data.len() as u32;

    // Update the section header offset in the ELF header
    elf_data[32..36].copy_from_slice(&section_header_offset.to_le_bytes());

    // Section Header Table
    // 0: NULL section
    let null_section = vec![0; 40];
    elf_data.extend_from_slice(&null_section);

    // 1: .text section (program code)
    let text_section = vec![
        0x01, 0x00, 0x00, 0x00, // Name offset (.text)
        0x01, 0x00, 0x00, 0x00, // Type: SHT_PROGBITS
        0x06, 0x00, 0x00, 0x00, // Flags: SHF_ALLOC | SHF_EXECINSTR
        0x00, 0x80, 0x00, 0x08, // Address
        0x54, 0x00, 0x00, 0x00, // Offset
        0x10, 0x00, 0x00, 0x00, // Size (16 bytes)
        0x00, 0x00, 0x00, 0x00, // Link
        0x00, 0x00, 0x00, 0x00, // Info
        0x04, 0x00, 0x00, 0x00, // Alignment
        0x00, 0x00, 0x00, 0x00, // Entry size
    ];
    elf_data.extend_from_slice(&text_section);

    // 2: ._dev_ident section (device identification)
    let dev_ident_section = vec![
        0x07, 0x00, 0x00, 0x00, // Name offset (._dev_ident)
        0x01, 0x00, 0x00, 0x00, // Type: SHT_PROGBITS
        0x03, 0x00, 0x00, 0x00, // Flags: SHF_ALLOC | SHF_WRITE
        0x10, 0x80, 0x00, 0x08, // Address
        0x64, 0x00, 0x00, 0x00, // Offset
        0x10, 0x00, 0x00, 0x00, // Size (16 bytes)
        0x00, 0x00, 0x00, 0x00, // Link
        0x00, 0x00, 0x00, 0x00, // Info
        0x04, 0x00, 0x00, 0x00, // Alignment
        0x00, 0x00, 0x00, 0x00, // Entry size
    ];
    elf_data.extend_from_slice(&dev_ident_section);

    // 3: .shstrtab section (string table)
    let shstrtab_section = vec![
        0x13, 0x00, 0x00, 0x00, // Name offset (.shstrtab)
        0x03, 0x00, 0x00, 0x00, // Type: SHT_STRTAB
        0x00, 0x00, 0x00, 0x00, // Flags
        0x00, 0x00, 0x00, 0x00, // Address
        0x00, 0x00, 0x00, 0x00, // Offset (will be updated)
        0x00, 0x00, 0x00, 0x00, // Size (will be updated)
        0x00, 0x00, 0x00, 0x00, // Link
        0x00, 0x00, 0x00, 0x00, // Info
        0x01, 0x00, 0x00, 0x00, // Alignment
        0x00, 0x00, 0x00, 0x00, // Entry size
    ];
    elf_data.extend_from_slice(&shstrtab_section);

    // String table
    let string_table_offset = elf_data.len() as u32;
    let string_table = b"\x00.text\x00._dev_ident\x00.shstrtab\x00";

    // Update string table section header
    let shstrtab_offset_in_header = section_header_offset as usize + 3 * 40 + 16;
    elf_data[shstrtab_offset_in_header..shstrtab_offset_in_header + 4]
        .copy_from_slice(&string_table_offset.to_le_bytes());
    elf_data[shstrtab_offset_in_header + 4..shstrtab_offset_in_header + 8]
        .copy_from_slice(&(string_table.len() as u32).to_le_bytes());

    elf_data.extend_from_slice(string_table);

    // Write to file
    fs::write(&path, &elf_data)?;

    println!("Created sample ELF file: {}", path.as_ref().display());
    println!("  • Contains ._dev_ident section at offset 0x64");
    println!("  • Device identification initialized to 0xFFFFFFFF");
    println!("  • File size: {} bytes", elf_data.len());

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_create_sample_elf() {
        let temp_file = NamedTempFile::new().unwrap();
        let result = create_sample_elf_file(temp_file.path());
        assert!(result.is_ok());

        // Verify the file was created and has content
        let metadata = fs::metadata(temp_file.path()).unwrap();
        assert!(metadata.len() > 0);

        // Verify it starts with ELF magic
        let data = fs::read(temp_file.path()).unwrap();
        assert_eq!(&data[0..4], b"\x7fELF");
    }
}
