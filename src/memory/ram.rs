//! 4KB RAM implementation for the CHIP-8 emulator.
//!
//! The CHIP-8 has 4KB of memory (4096 bytes), addressable from 0x000 to 0xFFF.
//! The first 512 bytes (0x000-0x1FF) are reserved for the interpreter.
//! Programs are loaded starting at address 0x200.

use thiserror::Error;

/// Memory size in bytes (4KB).
pub const MEMORY_SIZE: usize = 4096;

/// Address where programs are loaded.
pub const PROGRAM_START: u16 = 0x200;

/// Address where the font data begins.
pub const FONT_START: u16 = 0x050;

/// Size of each font character sprite (5 bytes per character).
pub const FONT_CHAR_SIZE: usize = 5;

/// Standard CHIP-8 font data (0-F, 5 bytes per character).
/// Each character is 4 pixels wide and 5 pixels tall.
pub const FONT_DATA: [u8; 80] = [
    // 0
    0xF0, 0x90, 0x90, 0x90, 0xF0,
    // 1
    0x20, 0x60, 0x20, 0x20, 0x70,
    // 2
    0xF0, 0x10, 0xF0, 0x80, 0xF0,
    // 3
    0xF0, 0x10, 0xF0, 0x10, 0xF0,
    // 4
    0x90, 0x90, 0xF0, 0x10, 0x10,
    // 5
    0xF0, 0x80, 0xF0, 0x10, 0xF0,
    // 6
    0xF0, 0x80, 0xF0, 0x90, 0xF0,
    // 7
    0xF0, 0x10, 0x20, 0x40, 0x40,
    // 8
    0xF0, 0x90, 0xF0, 0x90, 0xF0,
    // 9
    0xF0, 0x90, 0xF0, 0x10, 0xF0,
    // A
    0xF0, 0x90, 0xF0, 0x90, 0x90,
    // B
    0xE0, 0x90, 0xE0, 0x90, 0xE0,
    // C
    0xF0, 0x80, 0x80, 0x80, 0xF0,
    // D
    0xE0, 0x90, 0x90, 0x90, 0xE0,
    // E
    0xF0, 0x80, 0xF0, 0x80, 0xF0,
    // F
    0xF0, 0x80, 0xF0, 0x80, 0x80,
];

/// Errors that can occur during memory operations.
#[derive(Debug, Error, PartialEq)]
pub enum MemoryError {
    /// Attempted to access an address outside valid memory range.
    #[error("address {0:#06X} is out of bounds (max: {:#06X})", MEMORY_SIZE - 1)]
    AddressOutOfBounds(u16),

    /// ROM is too large to fit in available memory.
    #[error("ROM size {0} bytes exceeds available space ({} bytes)", MEMORY_SIZE - PROGRAM_START as usize)]
    RomTooLarge(usize),
}

/// 4KB RAM for the CHIP-8 emulator.
#[derive(Debug, Clone)]
pub struct Memory {
    /// The raw memory array.
    data: [u8; MEMORY_SIZE],
}

impl Default for Memory {
    fn default() -> Self {
        Self::new()
    }
}

impl Memory {
    /// Create a new Memory instance initialized with font data.
    ///
    /// Memory is zeroed except for the font data which is loaded
    /// at address 0x050.
    pub fn new() -> Self {
        let mut data = [0u8; MEMORY_SIZE];

        // Load font data at FONT_START (0x050)
        let font_start = FONT_START as usize;
        data[font_start..font_start + FONT_DATA.len()].copy_from_slice(&FONT_DATA);

        Self { data }
    }

    /// Read a single byte from the given address.
    ///
    /// # Arguments
    ///
    /// * `address` - The 16-bit address to read from (0x000-0xFFF)
    ///
    /// # Returns
    ///
    /// The byte at the given address, or an error if the address is out of bounds.
    pub fn read_byte(&self, address: u16) -> Result<u8, MemoryError> {
        let addr = address as usize;
        if addr >= MEMORY_SIZE {
            return Err(MemoryError::AddressOutOfBounds(address));
        }
        Ok(self.data[addr])
    }

    /// Write a single byte to the given address.
    ///
    /// # Arguments
    ///
    /// * `address` - The 16-bit address to write to (0x000-0xFFF)
    /// * `value` - The byte value to write
    ///
    /// # Returns
    ///
    /// Ok(()) on success, or an error if the address is out of bounds.
    pub fn write_byte(&mut self, address: u16, value: u8) -> Result<(), MemoryError> {
        let addr = address as usize;
        if addr >= MEMORY_SIZE {
            return Err(MemoryError::AddressOutOfBounds(address));
        }
        self.data[addr] = value;
        Ok(())
    }

    /// Read a 16-bit word (big-endian) from the given address.
    ///
    /// CHIP-8 opcodes are stored big-endian, so the byte at `address`
    /// is the high byte and the byte at `address + 1` is the low byte.
    ///
    /// # Arguments
    ///
    /// * `address` - The address of the high byte (0x000-0xFFE)
    ///
    /// # Returns
    ///
    /// The 16-bit word, or an error if the address is out of bounds.
    pub fn read_word(&self, address: u16) -> Result<u16, MemoryError> {
        let high = self.read_byte(address)?;
        let low = self.read_byte(address + 1)?;
        Ok(((high as u16) << 8) | (low as u16))
    }

    /// Load a ROM into memory starting at PROGRAM_START (0x200).
    ///
    /// # Arguments
    ///
    /// * `rom_data` - The raw bytes of the ROM to load
    ///
    /// # Returns
    ///
    /// Ok(()) on success, or an error if the ROM is too large.
    pub fn load_rom(&mut self, rom_data: &[u8]) -> Result<(), MemoryError> {
        let available_space = MEMORY_SIZE - PROGRAM_START as usize;
        if rom_data.len() > available_space {
            return Err(MemoryError::RomTooLarge(rom_data.len()));
        }

        let start = PROGRAM_START as usize;
        self.data[start..start + rom_data.len()].copy_from_slice(rom_data);
        Ok(())
    }

    /// Get the address of a font character sprite.
    ///
    /// # Arguments
    ///
    /// * `character` - The hex digit (0-F) to get the font address for
    ///
    /// # Returns
    ///
    /// The address where the character's sprite data begins.
    pub fn font_address(character: u8) -> u16 {
        FONT_START + (character as u16 * FONT_CHAR_SIZE as u16)
    }

    /// Read a slice of memory (for sprite data, etc.).
    ///
    /// # Arguments
    ///
    /// * `address` - Starting address
    /// * `length` - Number of bytes to read
    ///
    /// # Returns
    ///
    /// A slice of the requested bytes, or an error if out of bounds.
    pub fn read_slice(&self, address: u16, length: usize) -> Result<&[u8], MemoryError> {
        let start = address as usize;
        let end = start + length;
        if end > MEMORY_SIZE {
            return Err(MemoryError::AddressOutOfBounds(address + length as u16 - 1));
        }
        Ok(&self.data[start..end])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn memory_has_correct_size() {
        let mem = Memory::new();
        assert_eq!(mem.data.len(), MEMORY_SIZE);
        assert_eq!(mem.data.len(), 4096);
    }

    #[test]
    fn memory_initializes_to_zero_except_font() {
        let mem = Memory::new();

        // Check memory before font area is zero
        for addr in 0..FONT_START as usize {
            assert_eq!(mem.data[addr], 0, "Address {:#06X} should be zero", addr);
        }

        // Check memory after font area is zero
        let font_end = FONT_START as usize + FONT_DATA.len();
        for addr in font_end..MEMORY_SIZE {
            assert_eq!(mem.data[addr], 0, "Address {:#06X} should be zero", addr);
        }
    }

    #[test]
    fn font_data_is_loaded_at_correct_address() {
        let mem = Memory::new();
        let font_start = FONT_START as usize;

        for (i, &expected_byte) in FONT_DATA.iter().enumerate() {
            assert_eq!(
                mem.data[font_start + i],
                expected_byte,
                "Font byte at offset {} is incorrect",
                i
            );
        }
    }

    #[test]
    fn font_address_returns_correct_values() {
        // Character 0 should be at FONT_START
        assert_eq!(Memory::font_address(0), FONT_START);

        // Character 1 should be 5 bytes later
        assert_eq!(Memory::font_address(1), FONT_START + 5);

        // Character F (15) should be at FONT_START + 75
        assert_eq!(Memory::font_address(0xF), FONT_START + 75);
    }

    #[test]
    fn read_byte_returns_correct_value() {
        let mut mem = Memory::new();
        mem.data[0x200] = 0xAB;
        mem.data[0x201] = 0xCD;

        assert_eq!(mem.read_byte(0x200).unwrap(), 0xAB);
        assert_eq!(mem.read_byte(0x201).unwrap(), 0xCD);
    }

    #[test]
    fn read_byte_at_max_address_succeeds() {
        let mem = Memory::new();
        assert!(mem.read_byte(0xFFF).is_ok());
    }

    #[test]
    fn read_byte_out_of_bounds_returns_error() {
        let mem = Memory::new();
        let result = mem.read_byte(0x1000);
        assert_eq!(result, Err(MemoryError::AddressOutOfBounds(0x1000)));
    }

    #[test]
    fn write_byte_stores_value() {
        let mut mem = Memory::new();
        mem.write_byte(0x300, 0x42).unwrap();
        assert_eq!(mem.data[0x300], 0x42);
    }

    #[test]
    fn write_byte_out_of_bounds_returns_error() {
        let mut mem = Memory::new();
        let result = mem.write_byte(0x1000, 0x42);
        assert_eq!(result, Err(MemoryError::AddressOutOfBounds(0x1000)));
    }

    #[test]
    fn read_word_returns_big_endian_value() {
        let mut mem = Memory::new();
        mem.data[0x200] = 0x12;
        mem.data[0x201] = 0x34;

        // Big-endian: high byte first
        assert_eq!(mem.read_word(0x200).unwrap(), 0x1234);
    }

    #[test]
    fn read_word_at_boundary_returns_error() {
        let mem = Memory::new();
        // Reading word at 0xFFF would need to read 0x1000 which is out of bounds
        let result = mem.read_word(0xFFF);
        assert!(result.is_err());
    }

    #[test]
    fn load_rom_stores_data_at_program_start() {
        let mut mem = Memory::new();
        let rom = [0x00, 0xE0, 0x12, 0x00]; // CLS, JP 0x200

        mem.load_rom(&rom).unwrap();

        assert_eq!(mem.data[0x200], 0x00);
        assert_eq!(mem.data[0x201], 0xE0);
        assert_eq!(mem.data[0x202], 0x12);
        assert_eq!(mem.data[0x203], 0x00);
    }

    #[test]
    fn load_rom_does_not_affect_font_data() {
        let mut mem = Memory::new();
        let rom = [0x12, 0x34];

        mem.load_rom(&rom).unwrap();

        // Font data should still be intact
        let font_start = FONT_START as usize;
        assert_eq!(mem.data[font_start], FONT_DATA[0]);
    }

    #[test]
    fn load_rom_rejects_oversized_rom() {
        let mut mem = Memory::new();
        let max_rom_size = MEMORY_SIZE - PROGRAM_START as usize;
        let oversized_rom = vec![0u8; max_rom_size + 1];

        let result = mem.load_rom(&oversized_rom);
        assert_eq!(result, Err(MemoryError::RomTooLarge(max_rom_size + 1)));
    }

    #[test]
    fn load_rom_accepts_max_size_rom() {
        let mut mem = Memory::new();
        let max_rom_size = MEMORY_SIZE - PROGRAM_START as usize;
        let max_rom = vec![0xABu8; max_rom_size];

        assert!(mem.load_rom(&max_rom).is_ok());
        assert_eq!(mem.data[0xFFF], 0xAB);
    }

    #[test]
    fn read_slice_returns_correct_data() {
        let mut mem = Memory::new();
        mem.data[0x200] = 0x11;
        mem.data[0x201] = 0x22;
        mem.data[0x202] = 0x33;

        let slice = mem.read_slice(0x200, 3).unwrap();
        assert_eq!(slice, &[0x11, 0x22, 0x33]);
    }

    #[test]
    fn read_slice_out_of_bounds_returns_error() {
        let mem = Memory::new();
        let result = mem.read_slice(0xFFE, 5);
        assert!(result.is_err());
    }

    #[test]
    fn font_sprites_are_correct() {
        let mem = Memory::new();

        // Check digit '0' sprite
        let zero_addr = Memory::font_address(0) as usize;
        assert_eq!(mem.data[zero_addr], 0xF0);     // ****
        assert_eq!(mem.data[zero_addr + 1], 0x90); // *  *
        assert_eq!(mem.data[zero_addr + 2], 0x90); // *  *
        assert_eq!(mem.data[zero_addr + 3], 0x90); // *  *
        assert_eq!(mem.data[zero_addr + 4], 0xF0); // ****

        // Check digit 'F' sprite
        let f_addr = Memory::font_address(0xF) as usize;
        assert_eq!(mem.data[f_addr], 0xF0);     // ****
        assert_eq!(mem.data[f_addr + 1], 0x80); // *
        assert_eq!(mem.data[f_addr + 2], 0xF0); // ****
        assert_eq!(mem.data[f_addr + 3], 0x80); // *
        assert_eq!(mem.data[f_addr + 4], 0x80); // *
    }
}
