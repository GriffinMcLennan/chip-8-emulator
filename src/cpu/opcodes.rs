//! Opcode definitions and decoding for the CHIP-8 emulator.
//!
//! CHIP-8 has 35 opcodes, each 2 bytes long and stored big-endian.
//! Opcodes are decoded by examining the high nibble and sometimes
//! additional nibbles to determine the instruction type.

use thiserror::Error;

/// Errors that can occur during opcode decoding.
#[derive(Debug, Error, PartialEq)]
pub enum DecodeError {
    /// The opcode is not a valid CHIP-8 instruction.
    #[error("invalid opcode: {0:#06X}")]
    InvalidOpcode(u16),
}

/// Decoded CHIP-8 opcode.
///
/// Each variant represents one of the 35 CHIP-8 instructions,
/// with extracted parameters (register indices, addresses, immediates).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Opcode {
    // ===== System =====
    /// 00E0 - Clear the display.
    ClearScreen,

    /// 00EE - Return from a subroutine.
    Return,

    // ===== Flow Control =====
    /// 1NNN - Jump to address NNN.
    Jump {
        /// Target address (0x000-0xFFF).
        addr: u16,
    },

    /// 2NNN - Call subroutine at address NNN.
    Call {
        /// Target address (0x000-0xFFF).
        addr: u16,
    },

    /// BNNN - Jump to address NNN + V0.
    JumpV0 {
        /// Base address (0x000-0xFFF).
        addr: u16,
    },

    // ===== Conditionals (Skip) =====
    /// 3XNN - Skip next instruction if VX == NN.
    SkipEqImm {
        /// Register index (0-15).
        vx: usize,
        /// Immediate value to compare.
        byte: u8,
    },

    /// 4XNN - Skip next instruction if VX != NN.
    SkipNeImm {
        /// Register index (0-15).
        vx: usize,
        /// Immediate value to compare.
        byte: u8,
    },

    /// 5XY0 - Skip next instruction if VX == VY.
    SkipEqReg {
        /// First register index (0-15).
        vx: usize,
        /// Second register index (0-15).
        vy: usize,
    },

    /// 9XY0 - Skip next instruction if VX != VY.
    SkipNeReg {
        /// First register index (0-15).
        vx: usize,
        /// Second register index (0-15).
        vy: usize,
    },

    // ===== Register Operations =====
    /// 6XNN - Set VX = NN.
    LoadImm {
        /// Register index (0-15).
        vx: usize,
        /// Immediate value to load.
        byte: u8,
    },

    /// 7XNN - Set VX = VX + NN (no carry flag).
    AddImm {
        /// Register index (0-15).
        vx: usize,
        /// Immediate value to add.
        byte: u8,
    },

    /// 8XY0 - Set VX = VY.
    LoadReg {
        /// Destination register index (0-15).
        vx: usize,
        /// Source register index (0-15).
        vy: usize,
    },

    // ===== ALU Operations =====
    /// 8XY1 - Set VX = VX | VY.
    Or {
        /// Destination register index (0-15).
        vx: usize,
        /// Source register index (0-15).
        vy: usize,
    },

    /// 8XY2 - Set VX = VX & VY.
    And {
        /// Destination register index (0-15).
        vx: usize,
        /// Source register index (0-15).
        vy: usize,
    },

    /// 8XY3 - Set VX = VX ^ VY.
    Xor {
        /// Destination register index (0-15).
        vx: usize,
        /// Source register index (0-15).
        vy: usize,
    },

    /// 8XY4 - Set VX = VX + VY, set VF = carry.
    Add {
        /// Destination register index (0-15).
        vx: usize,
        /// Source register index (0-15).
        vy: usize,
    },

    /// 8XY5 - Set VX = VX - VY, set VF = NOT borrow.
    Sub {
        /// Destination register index (0-15).
        vx: usize,
        /// Source register index (0-15).
        vy: usize,
    },

    /// 8XY6 - Shift right. Behavior depends on quirk setting.
    ShiftRight {
        /// Destination register index (0-15).
        vx: usize,
        /// Source register index (0-15) - may be ignored.
        vy: usize,
    },

    /// 8XY7 - Set VX = VY - VX, set VF = NOT borrow.
    SubN {
        /// Destination register index (0-15).
        vx: usize,
        /// Source register index (0-15).
        vy: usize,
    },

    /// 8XYE - Shift left. Behavior depends on quirk setting.
    ShiftLeft {
        /// Destination register index (0-15).
        vx: usize,
        /// Source register index (0-15) - may be ignored.
        vy: usize,
    },

    // ===== Index Register =====
    /// ANNN - Set I = NNN.
    LoadI {
        /// Address to load into I.
        addr: u16,
    },

    /// FX1E - Set I = I + VX.
    AddI {
        /// Register index (0-15).
        vx: usize,
    },

    // ===== Memory Operations =====
    /// FX33 - Store BCD representation of VX at I, I+1, I+2.
    StoreBCD {
        /// Register index (0-15).
        vx: usize,
    },

    /// FX55 - Store V0 through VX in memory starting at I.
    StoreRegs {
        /// Last register to store (0-15).
        vx: usize,
    },

    /// FX65 - Read V0 through VX from memory starting at I.
    LoadRegs {
        /// Last register to load (0-15).
        vx: usize,
    },

    // ===== Timers =====
    /// FX07 - Set VX = delay timer.
    LoadDelayTimer {
        /// Register index (0-15).
        vx: usize,
    },

    /// FX15 - Set delay timer = VX.
    SetDelayTimer {
        /// Register index (0-15).
        vx: usize,
    },

    /// FX18 - Set sound timer = VX.
    SetSoundTimer {
        /// Register index (0-15).
        vx: usize,
    },

    // ===== Input =====
    /// EX9E - Skip next instruction if key VX is pressed.
    SkipKeyPressed {
        /// Register containing key value (0-15).
        vx: usize,
    },

    /// EXA1 - Skip next instruction if key VX is not pressed.
    SkipKeyNotPressed {
        /// Register containing key value (0-15).
        vx: usize,
    },

    /// FX0A - Wait for key press, store key value in VX.
    WaitKey {
        /// Register to store key value (0-15).
        vx: usize,
    },

    // ===== Display =====
    /// DXYN - Draw sprite at (VX, VY) with N bytes of sprite data at I.
    Draw {
        /// X coordinate register index (0-15).
        vx: usize,
        /// Y coordinate register index (0-15).
        vy: usize,
        /// Number of bytes (rows) in sprite (1-15).
        n: u8,
    },

    /// FX29 - Set I = location of sprite for digit VX.
    LoadFont {
        /// Register containing digit (0-15).
        vx: usize,
    },

    // ===== Random =====
    /// CXNN - Set VX = random byte AND NN.
    Random {
        /// Register index (0-15).
        vx: usize,
        /// Mask to AND with random value.
        mask: u8,
    },
}

/// Decode a 16-bit opcode into an Opcode enum.
///
/// # Arguments
///
/// * `word` - The 16-bit opcode to decode
///
/// # Returns
///
/// The decoded Opcode, or DecodeError if invalid.
pub fn decode(word: u16) -> Result<Opcode, DecodeError> {
    // Extract common nibbles
    let nibbles = (
        ((word & 0xF000) >> 12) as u8, // High nibble
        ((word & 0x0F00) >> 8) as u8,  // X
        ((word & 0x00F0) >> 4) as u8,  // Y
        (word & 0x000F) as u8,         // Low nibble (N)
    );

    let x = nibbles.1 as usize;
    let y = nibbles.2 as usize;
    let n = nibbles.3;
    let nn = (word & 0x00FF) as u8;
    let nnn = word & 0x0FFF;

    match nibbles {
        // 0x0XXX - System
        (0x0, 0x0, 0xE, 0x0) => Ok(Opcode::ClearScreen),
        (0x0, 0x0, 0xE, 0xE) => Ok(Opcode::Return),

        // 1NNN - Jump
        (0x1, _, _, _) => Ok(Opcode::Jump { addr: nnn }),

        // 2NNN - Call
        (0x2, _, _, _) => Ok(Opcode::Call { addr: nnn }),

        // 3XNN - Skip if VX == NN
        (0x3, _, _, _) => Ok(Opcode::SkipEqImm { vx: x, byte: nn }),

        // 4XNN - Skip if VX != NN
        (0x4, _, _, _) => Ok(Opcode::SkipNeImm { vx: x, byte: nn }),

        // 5XY0 - Skip if VX == VY
        (0x5, _, _, 0x0) => Ok(Opcode::SkipEqReg { vx: x, vy: y }),

        // 6XNN - Load immediate
        (0x6, _, _, _) => Ok(Opcode::LoadImm { vx: x, byte: nn }),

        // 7XNN - Add immediate
        (0x7, _, _, _) => Ok(Opcode::AddImm { vx: x, byte: nn }),

        // 8XYN - ALU operations
        (0x8, _, _, 0x0) => Ok(Opcode::LoadReg { vx: x, vy: y }),
        (0x8, _, _, 0x1) => Ok(Opcode::Or { vx: x, vy: y }),
        (0x8, _, _, 0x2) => Ok(Opcode::And { vx: x, vy: y }),
        (0x8, _, _, 0x3) => Ok(Opcode::Xor { vx: x, vy: y }),
        (0x8, _, _, 0x4) => Ok(Opcode::Add { vx: x, vy: y }),
        (0x8, _, _, 0x5) => Ok(Opcode::Sub { vx: x, vy: y }),
        (0x8, _, _, 0x6) => Ok(Opcode::ShiftRight { vx: x, vy: y }),
        (0x8, _, _, 0x7) => Ok(Opcode::SubN { vx: x, vy: y }),
        (0x8, _, _, 0xE) => Ok(Opcode::ShiftLeft { vx: x, vy: y }),

        // 9XY0 - Skip if VX != VY
        (0x9, _, _, 0x0) => Ok(Opcode::SkipNeReg { vx: x, vy: y }),

        // ANNN - Load I
        (0xA, _, _, _) => Ok(Opcode::LoadI { addr: nnn }),

        // BNNN - Jump V0
        (0xB, _, _, _) => Ok(Opcode::JumpV0 { addr: nnn }),

        // CXNN - Random
        (0xC, _, _, _) => Ok(Opcode::Random { vx: x, mask: nn }),

        // DXYN - Draw
        (0xD, _, _, _) => Ok(Opcode::Draw { vx: x, vy: y, n }),

        // EXNN - Input
        (0xE, _, 0x9, 0xE) => Ok(Opcode::SkipKeyPressed { vx: x }),
        (0xE, _, 0xA, 0x1) => Ok(Opcode::SkipKeyNotPressed { vx: x }),

        // FXNN - Misc
        (0xF, _, 0x0, 0x7) => Ok(Opcode::LoadDelayTimer { vx: x }),
        (0xF, _, 0x0, 0xA) => Ok(Opcode::WaitKey { vx: x }),
        (0xF, _, 0x1, 0x5) => Ok(Opcode::SetDelayTimer { vx: x }),
        (0xF, _, 0x1, 0x8) => Ok(Opcode::SetSoundTimer { vx: x }),
        (0xF, _, 0x1, 0xE) => Ok(Opcode::AddI { vx: x }),
        (0xF, _, 0x2, 0x9) => Ok(Opcode::LoadFont { vx: x }),
        (0xF, _, 0x3, 0x3) => Ok(Opcode::StoreBCD { vx: x }),
        (0xF, _, 0x5, 0x5) => Ok(Opcode::StoreRegs { vx: x }),
        (0xF, _, 0x6, 0x5) => Ok(Opcode::LoadRegs { vx: x }),

        // Invalid opcode
        _ => Err(DecodeError::InvalidOpcode(word)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    // ===== System Instructions =====

    #[test]
    fn decode_clear_screen() {
        assert_eq!(decode(0x00E0).unwrap(), Opcode::ClearScreen);
    }

    #[test]
    fn decode_return() {
        assert_eq!(decode(0x00EE).unwrap(), Opcode::Return);
    }

    // ===== Flow Control =====

    #[test]
    fn decode_jump() {
        assert_eq!(decode(0x1234).unwrap(), Opcode::Jump { addr: 0x234 });
        assert_eq!(decode(0x1FFF).unwrap(), Opcode::Jump { addr: 0xFFF });
        assert_eq!(decode(0x1000).unwrap(), Opcode::Jump { addr: 0x000 });
    }

    #[test]
    fn decode_call() {
        assert_eq!(decode(0x2456).unwrap(), Opcode::Call { addr: 0x456 });
        assert_eq!(decode(0x2FFF).unwrap(), Opcode::Call { addr: 0xFFF });
    }

    #[test]
    fn decode_jump_v0() {
        assert_eq!(decode(0xB123).unwrap(), Opcode::JumpV0 { addr: 0x123 });
        assert_eq!(decode(0xBFFF).unwrap(), Opcode::JumpV0 { addr: 0xFFF });
    }

    // ===== Conditionals =====

    #[test]
    fn decode_skip_eq_imm() {
        assert_eq!(decode(0x3A42).unwrap(), Opcode::SkipEqImm { vx: 0xA, byte: 0x42 });
        assert_eq!(decode(0x30FF).unwrap(), Opcode::SkipEqImm { vx: 0x0, byte: 0xFF });
    }

    #[test]
    fn decode_skip_ne_imm() {
        assert_eq!(decode(0x4B99).unwrap(), Opcode::SkipNeImm { vx: 0xB, byte: 0x99 });
        assert_eq!(decode(0x4F00).unwrap(), Opcode::SkipNeImm { vx: 0xF, byte: 0x00 });
    }

    #[test]
    fn decode_skip_eq_reg() {
        assert_eq!(decode(0x5120).unwrap(), Opcode::SkipEqReg { vx: 0x1, vy: 0x2 });
        assert_eq!(decode(0x5AB0).unwrap(), Opcode::SkipEqReg { vx: 0xA, vy: 0xB });
    }

    #[test]
    fn decode_skip_ne_reg() {
        assert_eq!(decode(0x9340).unwrap(), Opcode::SkipNeReg { vx: 0x3, vy: 0x4 });
        assert_eq!(decode(0x9EF0).unwrap(), Opcode::SkipNeReg { vx: 0xE, vy: 0xF });
    }

    // ===== Register Operations =====

    #[test]
    fn decode_load_imm() {
        assert_eq!(decode(0x6A12).unwrap(), Opcode::LoadImm { vx: 0xA, byte: 0x12 });
        assert_eq!(decode(0x60FF).unwrap(), Opcode::LoadImm { vx: 0x0, byte: 0xFF });
    }

    #[test]
    fn decode_add_imm() {
        assert_eq!(decode(0x7B34).unwrap(), Opcode::AddImm { vx: 0xB, byte: 0x34 });
        assert_eq!(decode(0x7F01).unwrap(), Opcode::AddImm { vx: 0xF, byte: 0x01 });
    }

    #[test]
    fn decode_load_reg() {
        assert_eq!(decode(0x8120).unwrap(), Opcode::LoadReg { vx: 0x1, vy: 0x2 });
        assert_eq!(decode(0x8AB0).unwrap(), Opcode::LoadReg { vx: 0xA, vy: 0xB });
    }

    // ===== ALU Operations =====

    #[test]
    fn decode_or() {
        assert_eq!(decode(0x8121).unwrap(), Opcode::Or { vx: 0x1, vy: 0x2 });
        assert_eq!(decode(0x8CD1).unwrap(), Opcode::Or { vx: 0xC, vy: 0xD });
    }

    #[test]
    fn decode_and() {
        assert_eq!(decode(0x8122).unwrap(), Opcode::And { vx: 0x1, vy: 0x2 });
        assert_eq!(decode(0x8EF2).unwrap(), Opcode::And { vx: 0xE, vy: 0xF });
    }

    #[test]
    fn decode_xor() {
        assert_eq!(decode(0x8123).unwrap(), Opcode::Xor { vx: 0x1, vy: 0x2 });
        assert_eq!(decode(0x8453).unwrap(), Opcode::Xor { vx: 0x4, vy: 0x5 });
    }

    #[test]
    fn decode_add() {
        assert_eq!(decode(0x8124).unwrap(), Opcode::Add { vx: 0x1, vy: 0x2 });
        assert_eq!(decode(0x8674).unwrap(), Opcode::Add { vx: 0x6, vy: 0x7 });
    }

    #[test]
    fn decode_sub() {
        assert_eq!(decode(0x8125).unwrap(), Opcode::Sub { vx: 0x1, vy: 0x2 });
        assert_eq!(decode(0x8895).unwrap(), Opcode::Sub { vx: 0x8, vy: 0x9 });
    }

    #[test]
    fn decode_shift_right() {
        assert_eq!(decode(0x8126).unwrap(), Opcode::ShiftRight { vx: 0x1, vy: 0x2 });
        assert_eq!(decode(0x8AB6).unwrap(), Opcode::ShiftRight { vx: 0xA, vy: 0xB });
    }

    #[test]
    fn decode_sub_n() {
        assert_eq!(decode(0x8127).unwrap(), Opcode::SubN { vx: 0x1, vy: 0x2 });
        assert_eq!(decode(0x8CD7).unwrap(), Opcode::SubN { vx: 0xC, vy: 0xD });
    }

    #[test]
    fn decode_shift_left() {
        assert_eq!(decode(0x812E).unwrap(), Opcode::ShiftLeft { vx: 0x1, vy: 0x2 });
        assert_eq!(decode(0x8EFE).unwrap(), Opcode::ShiftLeft { vx: 0xE, vy: 0xF });
    }

    // ===== Index Register =====

    #[test]
    fn decode_load_i() {
        assert_eq!(decode(0xA123).unwrap(), Opcode::LoadI { addr: 0x123 });
        assert_eq!(decode(0xAFFF).unwrap(), Opcode::LoadI { addr: 0xFFF });
    }

    #[test]
    fn decode_add_i() {
        assert_eq!(decode(0xF51E).unwrap(), Opcode::AddI { vx: 0x5 });
        assert_eq!(decode(0xFF1E).unwrap(), Opcode::AddI { vx: 0xF });
    }

    // ===== Memory Operations =====

    #[test]
    fn decode_store_bcd() {
        assert_eq!(decode(0xF233).unwrap(), Opcode::StoreBCD { vx: 0x2 });
        assert_eq!(decode(0xFA33).unwrap(), Opcode::StoreBCD { vx: 0xA });
    }

    #[test]
    fn decode_store_regs() {
        assert_eq!(decode(0xF355).unwrap(), Opcode::StoreRegs { vx: 0x3 });
        assert_eq!(decode(0xFF55).unwrap(), Opcode::StoreRegs { vx: 0xF });
    }

    #[test]
    fn decode_load_regs() {
        assert_eq!(decode(0xF465).unwrap(), Opcode::LoadRegs { vx: 0x4 });
        assert_eq!(decode(0xF065).unwrap(), Opcode::LoadRegs { vx: 0x0 });
    }

    // ===== Timers =====

    #[test]
    fn decode_load_delay_timer() {
        assert_eq!(decode(0xF507).unwrap(), Opcode::LoadDelayTimer { vx: 0x5 });
        assert_eq!(decode(0xF007).unwrap(), Opcode::LoadDelayTimer { vx: 0x0 });
    }

    #[test]
    fn decode_set_delay_timer() {
        assert_eq!(decode(0xF615).unwrap(), Opcode::SetDelayTimer { vx: 0x6 });
        assert_eq!(decode(0xFE15).unwrap(), Opcode::SetDelayTimer { vx: 0xE });
    }

    #[test]
    fn decode_set_sound_timer() {
        assert_eq!(decode(0xF718).unwrap(), Opcode::SetSoundTimer { vx: 0x7 });
        assert_eq!(decode(0xFD18).unwrap(), Opcode::SetSoundTimer { vx: 0xD });
    }

    // ===== Input =====

    #[test]
    fn decode_skip_key_pressed() {
        assert_eq!(decode(0xE89E).unwrap(), Opcode::SkipKeyPressed { vx: 0x8 });
        assert_eq!(decode(0xE09E).unwrap(), Opcode::SkipKeyPressed { vx: 0x0 });
    }

    #[test]
    fn decode_skip_key_not_pressed() {
        assert_eq!(decode(0xE9A1).unwrap(), Opcode::SkipKeyNotPressed { vx: 0x9 });
        assert_eq!(decode(0xEFA1).unwrap(), Opcode::SkipKeyNotPressed { vx: 0xF });
    }

    #[test]
    fn decode_wait_key() {
        assert_eq!(decode(0xFA0A).unwrap(), Opcode::WaitKey { vx: 0xA });
        assert_eq!(decode(0xF00A).unwrap(), Opcode::WaitKey { vx: 0x0 });
    }

    // ===== Display =====

    #[test]
    fn decode_draw() {
        assert_eq!(decode(0xD125).unwrap(), Opcode::Draw { vx: 0x1, vy: 0x2, n: 0x5 });
        assert_eq!(decode(0xDABF).unwrap(), Opcode::Draw { vx: 0xA, vy: 0xB, n: 0xF });
        assert_eq!(decode(0xD001).unwrap(), Opcode::Draw { vx: 0x0, vy: 0x0, n: 0x1 });
    }

    #[test]
    fn decode_load_font() {
        assert_eq!(decode(0xFB29).unwrap(), Opcode::LoadFont { vx: 0xB });
        assert_eq!(decode(0xF029).unwrap(), Opcode::LoadFont { vx: 0x0 });
    }

    // ===== Random =====

    #[test]
    fn decode_random() {
        assert_eq!(decode(0xCC77).unwrap(), Opcode::Random { vx: 0xC, mask: 0x77 });
        assert_eq!(decode(0xC0FF).unwrap(), Opcode::Random { vx: 0x0, mask: 0xFF });
    }

    // ===== Invalid Opcodes =====

    #[test]
    fn decode_invalid_0x0_opcode() {
        assert_eq!(decode(0x0000).unwrap_err(), DecodeError::InvalidOpcode(0x0000));
        assert_eq!(decode(0x00E1).unwrap_err(), DecodeError::InvalidOpcode(0x00E1));
    }

    #[test]
    fn decode_invalid_5xy_opcode() {
        // 5XY0 is valid, but 5XY1-5XYF are not
        assert_eq!(decode(0x5121).unwrap_err(), DecodeError::InvalidOpcode(0x5121));
        assert_eq!(decode(0x512F).unwrap_err(), DecodeError::InvalidOpcode(0x512F));
    }

    #[test]
    fn decode_invalid_8xy_opcode() {
        // 8XY8, 8XY9, 8XYA-8XYD, 8XYF are invalid
        assert_eq!(decode(0x8128).unwrap_err(), DecodeError::InvalidOpcode(0x8128));
        assert_eq!(decode(0x8129).unwrap_err(), DecodeError::InvalidOpcode(0x8129));
        assert_eq!(decode(0x812A).unwrap_err(), DecodeError::InvalidOpcode(0x812A));
        assert_eq!(decode(0x812F).unwrap_err(), DecodeError::InvalidOpcode(0x812F));
    }

    #[test]
    fn decode_invalid_9xy_opcode() {
        // 9XY0 is valid, but 9XY1-9XYF are not
        assert_eq!(decode(0x9121).unwrap_err(), DecodeError::InvalidOpcode(0x9121));
    }

    #[test]
    fn decode_invalid_ex_opcode() {
        assert_eq!(decode(0xE100).unwrap_err(), DecodeError::InvalidOpcode(0xE100));
        assert_eq!(decode(0xE1FF).unwrap_err(), DecodeError::InvalidOpcode(0xE1FF));
    }

    #[test]
    fn decode_invalid_fx_opcode() {
        assert_eq!(decode(0xF100).unwrap_err(), DecodeError::InvalidOpcode(0xF100));
        assert_eq!(decode(0xF1FF).unwrap_err(), DecodeError::InvalidOpcode(0xF1FF));
    }

    // ===== Edge Cases =====

    #[test]
    fn decode_all_register_indices() {
        // Verify all register indices 0-F work correctly
        for vx in 0..16 {
            let opcode = 0x6000 | ((vx as u16) << 8) | 0x42;
            let decoded = decode(opcode).unwrap();
            assert_eq!(decoded, Opcode::LoadImm { vx, byte: 0x42 });
        }
    }

    #[test]
    fn decode_all_addresses() {
        // Test min and max addresses
        assert_eq!(decode(0x1000).unwrap(), Opcode::Jump { addr: 0x000 });
        assert_eq!(decode(0x1FFF).unwrap(), Opcode::Jump { addr: 0xFFF });
    }

    #[test]
    fn decode_all_bytes() {
        // Test min and max byte values
        assert_eq!(decode(0x6000).unwrap(), Opcode::LoadImm { vx: 0, byte: 0x00 });
        assert_eq!(decode(0x60FF).unwrap(), Opcode::LoadImm { vx: 0, byte: 0xFF });
    }
}
