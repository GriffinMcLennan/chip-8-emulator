//! CPU execution engine for the CHIP-8 emulator.
//!
//! This module implements the fetch-decode-execute cycle and
//! executes all 35 CHIP-8 opcodes.

use thiserror::Error;
use rand::Rng;

use crate::config::Config;
use crate::cpu::opcodes::{decode, DecodeError, Opcode};
use crate::cpu::registers::Registers;
use crate::display::Display;
use crate::input::Keypad;
use crate::memory::{Memory, MemoryError, Stack, StackError};

/// Errors that can occur during CPU execution.
#[derive(Debug, Error)]
pub enum CpuError {
    /// Memory access error.
    #[error("memory error: {0}")]
    Memory(#[from] MemoryError),

    /// Stack error.
    #[error("stack error: {0}")]
    Stack(#[from] StackError),

    /// Invalid opcode.
    #[error("decode error: {0}")]
    Decode(#[from] DecodeError),
}

/// Execution state for blocking instructions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CpuState {
    /// CPU is running normally.
    Running,
    /// CPU is waiting for a key press (FX0A instruction).
    WaitingForKey { target_register: usize },
}

/// CHIP-8 CPU execution engine.
#[derive(Debug)]
pub struct Cpu {
    /// CPU registers.
    pub registers: Registers,
    /// Call stack.
    pub stack: Stack,
    /// Current execution state.
    pub state: CpuState,
    /// RNG for random number generation.
    rng: rand::rngs::ThreadRng,
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new()
    }
}

impl Cpu {
    /// Create a new CPU in initial state.
    pub fn new() -> Self {
        Self {
            registers: Registers::new(),
            stack: Stack::new(),
            state: CpuState::Running,
            rng: rand::thread_rng(),
        }
    }

    /// Fetch the next instruction from memory.
    ///
    /// # Arguments
    ///
    /// * `memory` - Memory to fetch from
    ///
    /// # Returns
    ///
    /// The 16-bit opcode at the current PC.
    pub fn fetch(&self, memory: &Memory) -> Result<u16, CpuError> {
        Ok(memory.read_word(self.registers.get_pc())?)
    }

    /// Execute a single instruction.
    ///
    /// # Arguments
    ///
    /// * `memory` - System memory
    /// * `display` - Display framebuffer
    /// * `keypad` - Input keypad
    /// * `config` - Emulator configuration (for quirks)
    ///
    /// # Returns
    ///
    /// Ok(()) on success, or CpuError on failure.
    pub fn step(
        &mut self,
        memory: &mut Memory,
        display: &mut Display,
        keypad: &Keypad,
        config: &Config,
    ) -> Result<(), CpuError> {
        // Handle waiting for key state
        if let CpuState::WaitingForKey { target_register } = self.state {
            if let Some(key) = keypad.get_pressed_key() {
                self.registers.set_v(target_register, key);
                self.state = CpuState::Running;
                self.registers.increment_pc();
            }
            return Ok(());
        }

        // Fetch
        let word = self.fetch(memory)?;

        // Decode
        let opcode = decode(word)?;

        // Execute
        self.execute(opcode, memory, display, keypad, config)?;

        Ok(())
    }

    /// Execute a decoded opcode.
    fn execute(
        &mut self,
        opcode: Opcode,
        memory: &mut Memory,
        display: &mut Display,
        keypad: &Keypad,
        config: &Config,
    ) -> Result<(), CpuError> {
        match opcode {
            // ===== System =====
            Opcode::ClearScreen => {
                display.clear();
                self.registers.increment_pc();
            }

            Opcode::Return => {
                let addr = self.stack.pop()?;
                self.registers.set_pc(addr);
                self.registers.increment_pc();
            }

            // ===== Flow Control =====
            Opcode::Jump { addr } => {
                self.registers.set_pc(addr);
            }

            Opcode::Call { addr } => {
                self.stack.push(self.registers.get_pc())?;
                self.registers.set_pc(addr);
            }

            Opcode::JumpV0 { addr } => {
                let offset = self.registers.get_v(0) as u16;
                self.registers.set_pc(addr.wrapping_add(offset));
            }

            // ===== Conditionals =====
            Opcode::SkipEqImm { vx, byte } => {
                if self.registers.get_v(vx) == byte {
                    self.registers.increment_pc();
                }
                self.registers.increment_pc();
            }

            Opcode::SkipNeImm { vx, byte } => {
                if self.registers.get_v(vx) != byte {
                    self.registers.increment_pc();
                }
                self.registers.increment_pc();
            }

            Opcode::SkipEqReg { vx, vy } => {
                if self.registers.get_v(vx) == self.registers.get_v(vy) {
                    self.registers.increment_pc();
                }
                self.registers.increment_pc();
            }

            Opcode::SkipNeReg { vx, vy } => {
                if self.registers.get_v(vx) != self.registers.get_v(vy) {
                    self.registers.increment_pc();
                }
                self.registers.increment_pc();
            }

            // ===== Register Operations =====
            Opcode::LoadImm { vx, byte } => {
                self.registers.set_v(vx, byte);
                self.registers.increment_pc();
            }

            Opcode::AddImm { vx, byte } => {
                let result = self.registers.get_v(vx).wrapping_add(byte);
                self.registers.set_v(vx, result);
                self.registers.increment_pc();
            }

            Opcode::LoadReg { vx, vy } => {
                self.registers.set_v(vx, self.registers.get_v(vy));
                self.registers.increment_pc();
            }

            // ===== ALU Operations =====
            Opcode::Or { vx, vy } => {
                let result = self.registers.get_v(vx) | self.registers.get_v(vy);
                self.registers.set_v(vx, result);
                self.registers.increment_pc();
            }

            Opcode::And { vx, vy } => {
                let result = self.registers.get_v(vx) & self.registers.get_v(vy);
                self.registers.set_v(vx, result);
                self.registers.increment_pc();
            }

            Opcode::Xor { vx, vy } => {
                let result = self.registers.get_v(vx) ^ self.registers.get_v(vy);
                self.registers.set_v(vx, result);
                self.registers.increment_pc();
            }

            Opcode::Add { vx, vy } => {
                let vx_val = self.registers.get_v(vx);
                let vy_val = self.registers.get_v(vy);
                let (result, overflow) = vx_val.overflowing_add(vy_val);
                self.registers.set_v(vx, result);
                self.registers.set_flag(if overflow { 1 } else { 0 });
                self.registers.increment_pc();
            }

            Opcode::Sub { vx, vy } => {
                let vx_val = self.registers.get_v(vx);
                let vy_val = self.registers.get_v(vy);
                let (result, borrow) = vx_val.overflowing_sub(vy_val);
                self.registers.set_v(vx, result);
                // VF = NOT borrow (1 if VX >= VY)
                self.registers.set_flag(if !borrow { 1 } else { 0 });
                self.registers.increment_pc();
            }

            Opcode::ShiftRight { vx, vy } => {
                let source = if config.shift_quirk {
                    self.registers.get_v(vy)
                } else {
                    self.registers.get_v(vx)
                };
                let lsb = source & 1;
                self.registers.set_v(vx, source >> 1);
                self.registers.set_flag(lsb);
                self.registers.increment_pc();
            }

            Opcode::SubN { vx, vy } => {
                let vx_val = self.registers.get_v(vx);
                let vy_val = self.registers.get_v(vy);
                let (result, borrow) = vy_val.overflowing_sub(vx_val);
                self.registers.set_v(vx, result);
                // VF = NOT borrow (1 if VY >= VX)
                self.registers.set_flag(if !borrow { 1 } else { 0 });
                self.registers.increment_pc();
            }

            Opcode::ShiftLeft { vx, vy } => {
                let source = if config.shift_quirk {
                    self.registers.get_v(vy)
                } else {
                    self.registers.get_v(vx)
                };
                let msb = (source >> 7) & 1;
                self.registers.set_v(vx, source << 1);
                self.registers.set_flag(msb);
                self.registers.increment_pc();
            }

            // ===== Index Register =====
            Opcode::LoadI { addr } => {
                self.registers.set_i(addr);
                self.registers.increment_pc();
            }

            Opcode::AddI { vx } => {
                let result = self.registers.get_i().wrapping_add(self.registers.get_v(vx) as u16);
                self.registers.set_i(result);
                self.registers.increment_pc();
            }

            // ===== Memory Operations =====
            Opcode::StoreBCD { vx } => {
                let value = self.registers.get_v(vx);
                let i = self.registers.get_i();
                memory.write_byte(i, value / 100)?;
                memory.write_byte(i + 1, (value / 10) % 10)?;
                memory.write_byte(i + 2, value % 10)?;
                self.registers.increment_pc();
            }

            Opcode::StoreRegs { vx } => {
                let i = self.registers.get_i();
                for reg in 0..=vx {
                    memory.write_byte(i + reg as u16, self.registers.get_v(reg))?;
                }
                if config.load_store_quirk {
                    self.registers.set_i(i + vx as u16 + 1);
                }
                self.registers.increment_pc();
            }

            Opcode::LoadRegs { vx } => {
                let i = self.registers.get_i();
                for reg in 0..=vx {
                    let value = memory.read_byte(i + reg as u16)?;
                    self.registers.set_v(reg, value);
                }
                if config.load_store_quirk {
                    self.registers.set_i(i + vx as u16 + 1);
                }
                self.registers.increment_pc();
            }

            // ===== Timers =====
            Opcode::LoadDelayTimer { vx } => {
                self.registers.set_v(vx, self.registers.get_delay_timer());
                self.registers.increment_pc();
            }

            Opcode::SetDelayTimer { vx } => {
                self.registers.set_delay_timer(self.registers.get_v(vx));
                self.registers.increment_pc();
            }

            Opcode::SetSoundTimer { vx } => {
                self.registers.set_sound_timer(self.registers.get_v(vx));
                self.registers.increment_pc();
            }

            // ===== Input =====
            Opcode::SkipKeyPressed { vx } => {
                let key = self.registers.get_v(vx);
                if keypad.is_pressed(key) {
                    self.registers.increment_pc();
                }
                self.registers.increment_pc();
            }

            Opcode::SkipKeyNotPressed { vx } => {
                let key = self.registers.get_v(vx);
                if !keypad.is_pressed(key) {
                    self.registers.increment_pc();
                }
                self.registers.increment_pc();
            }

            Opcode::WaitKey { vx } => {
                // Check if a key is already pressed
                if let Some(key) = keypad.get_pressed_key() {
                    self.registers.set_v(vx, key);
                    self.registers.increment_pc();
                } else {
                    // Enter waiting state - don't increment PC
                    self.state = CpuState::WaitingForKey { target_register: vx };
                }
            }

            // ===== Display =====
            Opcode::Draw { vx, vy, n } => {
                let x = self.registers.get_v(vx) as usize;
                let y = self.registers.get_v(vy) as usize;
                let i = self.registers.get_i();
                let sprite = memory.read_slice(i, n as usize)?;
                let collision = display.draw_sprite(x, y, sprite, config.wrap_sprites);
                self.registers.set_flag(if collision { 1 } else { 0 });
                self.registers.increment_pc();
            }

            Opcode::LoadFont { vx } => {
                let digit = self.registers.get_v(vx) & 0x0F; // Mask to 0-F
                self.registers.set_i(Memory::font_address(digit));
                self.registers.increment_pc();
            }

            // ===== Random =====
            Opcode::Random { vx, mask } => {
                let random: u8 = self.rng.gen();
                self.registers.set_v(vx, random & mask);
                self.registers.increment_pc();
            }
        }

        Ok(())
    }

    /// Reset the CPU to initial state.
    pub fn reset(&mut self) {
        self.registers = Registers::new();
        self.stack = Stack::new();
        self.state = CpuState::Running;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    fn setup() -> (Cpu, Memory, Display, Keypad, Config) {
        (
            Cpu::new(),
            Memory::new(),
            Display::new(),
            Keypad::new(),
            Config::default(),
        )
    }

    fn load_opcode(memory: &mut Memory, opcode: u16) {
        let pc = 0x200;
        memory.write_byte(pc, (opcode >> 8) as u8).unwrap();
        memory.write_byte(pc + 1, (opcode & 0xFF) as u8).unwrap();
    }

    // ===== System Instructions =====

    #[test]
    fn execute_clear_screen() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x00E0);

        // Set some pixels
        display.set_pixel(10, 10, true);
        display.set_pixel(20, 20, true);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert!(!display.get_pixel(10, 10));
        assert!(!display.get_pixel(20, 20));
        assert_eq!(cpu.registers.get_pc(), 0x202);
    }

    #[test]
    fn execute_return() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();

        // Push a return address
        cpu.stack.push(0x300).unwrap();
        load_opcode(&mut memory, 0x00EE);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_pc(), 0x302);
    }

    // ===== Flow Control =====

    #[test]
    fn execute_jump() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x1456); // JP 0x456

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_pc(), 0x456);
    }

    #[test]
    fn execute_call() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x2300); // CALL 0x300

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_pc(), 0x300);
        assert_eq!(cpu.stack.pop().unwrap(), 0x200);
    }

    #[test]
    fn execute_jump_v0() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0xB100); // JP V0, 0x100
        cpu.registers.set_v(0, 0x50);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_pc(), 0x150);
    }

    // ===== Conditionals =====

    #[test]
    fn execute_skip_eq_imm_equal() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x3142); // SE V1, 0x42
        cpu.registers.set_v(1, 0x42);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_pc(), 0x204); // Skipped
    }

    #[test]
    fn execute_skip_eq_imm_not_equal() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x3142); // SE V1, 0x42
        cpu.registers.set_v(1, 0x00);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_pc(), 0x202); // Not skipped
    }

    #[test]
    fn execute_skip_ne_imm() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x4142); // SNE V1, 0x42
        cpu.registers.set_v(1, 0x00);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_pc(), 0x204); // Skipped
    }

    #[test]
    fn execute_skip_eq_reg() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x5120); // SE V1, V2
        cpu.registers.set_v(1, 0x42);
        cpu.registers.set_v(2, 0x42);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_pc(), 0x204); // Skipped
    }

    #[test]
    fn execute_skip_ne_reg() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x9120); // SNE V1, V2
        cpu.registers.set_v(1, 0x42);
        cpu.registers.set_v(2, 0x00);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_pc(), 0x204); // Skipped
    }

    // ===== Register Operations =====

    #[test]
    fn execute_load_imm() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x6A42); // LD VA, 0x42

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(0xA), 0x42);
        assert_eq!(cpu.registers.get_pc(), 0x202);
    }

    #[test]
    fn execute_add_imm() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x7105); // ADD V1, 5
        cpu.registers.set_v(1, 10);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(1), 15);
    }

    #[test]
    fn execute_add_imm_wraps() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x7101); // ADD V1, 1
        cpu.registers.set_v(1, 255);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(1), 0); // Wrapped
    }

    #[test]
    fn execute_load_reg() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x8120); // LD V1, V2
        cpu.registers.set_v(2, 0x42);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(1), 0x42);
    }

    // ===== ALU Operations =====

    #[test]
    fn execute_or() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x8121); // OR V1, V2
        cpu.registers.set_v(1, 0x0F);
        cpu.registers.set_v(2, 0xF0);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(1), 0xFF);
    }

    #[test]
    fn execute_and() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x8122); // AND V1, V2
        cpu.registers.set_v(1, 0x0F);
        cpu.registers.set_v(2, 0xFF);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(1), 0x0F);
    }

    #[test]
    fn execute_xor() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x8123); // XOR V1, V2
        cpu.registers.set_v(1, 0xFF);
        cpu.registers.set_v(2, 0x0F);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(1), 0xF0);
    }

    #[test]
    fn execute_add_with_carry() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x8124); // ADD V1, V2
        cpu.registers.set_v(1, 0xFF);
        cpu.registers.set_v(2, 0x02);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(1), 0x01);
        assert_eq!(cpu.registers.get_flag(), 1); // Carry
    }

    #[test]
    fn execute_add_no_carry() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x8124); // ADD V1, V2
        cpu.registers.set_v(1, 0x10);
        cpu.registers.set_v(2, 0x20);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(1), 0x30);
        assert_eq!(cpu.registers.get_flag(), 0); // No carry
    }

    #[test]
    fn execute_sub_no_borrow() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x8125); // SUB V1, V2
        cpu.registers.set_v(1, 0x20);
        cpu.registers.set_v(2, 0x10);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(1), 0x10);
        assert_eq!(cpu.registers.get_flag(), 1); // NOT borrow
    }

    #[test]
    fn execute_sub_with_borrow() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x8125); // SUB V1, V2
        cpu.registers.set_v(1, 0x10);
        cpu.registers.set_v(2, 0x20);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(1), 0xF0); // Wrapped
        assert_eq!(cpu.registers.get_flag(), 0); // Borrow occurred
    }

    #[test]
    fn execute_shift_right_modern() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x8126); // SHR V1
        cpu.registers.set_v(1, 0b00000011);
        cpu.registers.set_v(2, 0xFF); // Should be ignored

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(1), 0b00000001);
        assert_eq!(cpu.registers.get_flag(), 1); // LSB was 1
    }

    #[test]
    fn execute_shift_right_original_quirk() {
        let (mut cpu, mut memory, mut display, keypad, mut config) = setup();
        config.shift_quirk = true;
        load_opcode(&mut memory, 0x8126); // SHR V1, V2
        cpu.registers.set_v(1, 0x00);
        cpu.registers.set_v(2, 0b00000010);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(1), 0b00000001); // V2 >> 1
        assert_eq!(cpu.registers.get_flag(), 0); // LSB was 0
    }

    #[test]
    fn execute_subn() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x8127); // SUBN V1, V2
        cpu.registers.set_v(1, 0x10);
        cpu.registers.set_v(2, 0x30);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(1), 0x20); // V2 - V1
        assert_eq!(cpu.registers.get_flag(), 1); // NOT borrow
    }

    #[test]
    fn execute_shift_left_modern() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0x812E); // SHL V1
        cpu.registers.set_v(1, 0b11000000);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(1), 0b10000000);
        assert_eq!(cpu.registers.get_flag(), 1); // MSB was 1
    }

    // ===== Index Register =====

    #[test]
    fn execute_load_i() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0xA123); // LD I, 0x123

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_i(), 0x123);
    }

    #[test]
    fn execute_add_i() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0xF11E); // ADD I, V1
        cpu.registers.set_i(0x100);
        cpu.registers.set_v(1, 0x50);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_i(), 0x150);
    }

    // ===== Memory Operations =====

    #[test]
    fn execute_store_bcd() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0xF133); // LD B, V1
        cpu.registers.set_i(0x300);
        cpu.registers.set_v(1, 234);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(memory.read_byte(0x300).unwrap(), 2); // Hundreds
        assert_eq!(memory.read_byte(0x301).unwrap(), 3); // Tens
        assert_eq!(memory.read_byte(0x302).unwrap(), 4); // Ones
    }

    #[test]
    fn execute_store_regs() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0xF255); // LD [I], V2
        cpu.registers.set_i(0x300);
        cpu.registers.set_v(0, 0xAA);
        cpu.registers.set_v(1, 0xBB);
        cpu.registers.set_v(2, 0xCC);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(memory.read_byte(0x300).unwrap(), 0xAA);
        assert_eq!(memory.read_byte(0x301).unwrap(), 0xBB);
        assert_eq!(memory.read_byte(0x302).unwrap(), 0xCC);
    }

    #[test]
    fn execute_load_regs() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0xF265); // LD V2, [I]
        cpu.registers.set_i(0x300);
        memory.write_byte(0x300, 0x11).unwrap();
        memory.write_byte(0x301, 0x22).unwrap();
        memory.write_byte(0x302, 0x33).unwrap();

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(0), 0x11);
        assert_eq!(cpu.registers.get_v(1), 0x22);
        assert_eq!(cpu.registers.get_v(2), 0x33);
    }

    #[test]
    fn execute_store_regs_with_quirk() {
        let (mut cpu, mut memory, mut display, keypad, mut config) = setup();
        config.load_store_quirk = true;
        load_opcode(&mut memory, 0xF255); // LD [I], V2
        cpu.registers.set_i(0x300);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_i(), 0x303); // I incremented
    }

    // ===== Timers =====

    #[test]
    fn execute_load_delay_timer() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0xF107); // LD V1, DT
        cpu.registers.set_delay_timer(42);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(1), 42);
    }

    #[test]
    fn execute_set_delay_timer() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0xF115); // LD DT, V1
        cpu.registers.set_v(1, 60);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_delay_timer(), 60);
    }

    #[test]
    fn execute_set_sound_timer() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0xF118); // LD ST, V1
        cpu.registers.set_v(1, 30);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_sound_timer(), 30);
    }

    // ===== Input =====

    #[test]
    fn execute_skip_key_pressed() {
        let (mut cpu, mut memory, mut display, mut keypad, config) = setup();
        load_opcode(&mut memory, 0xE19E); // SKP V1
        cpu.registers.set_v(1, 0x5);
        keypad.press(0x5);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_pc(), 0x204); // Skipped
    }

    #[test]
    fn execute_skip_key_not_pressed() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0xE1A1); // SKNP V1
        cpu.registers.set_v(1, 0x5);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_pc(), 0x204); // Skipped (key not pressed)
    }

    #[test]
    fn execute_wait_key_immediate() {
        let (mut cpu, mut memory, mut display, mut keypad, config) = setup();
        load_opcode(&mut memory, 0xF10A); // LD V1, K
        keypad.press(0xA);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(1), 0xA);
        assert_eq!(cpu.state, CpuState::Running);
        assert_eq!(cpu.registers.get_pc(), 0x202);
    }

    #[test]
    fn execute_wait_key_blocks() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0xF10A); // LD V1, K

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.state, CpuState::WaitingForKey { target_register: 1 });
        assert_eq!(cpu.registers.get_pc(), 0x200); // PC not incremented
    }

    #[test]
    fn execute_wait_key_resumes() {
        let (mut cpu, mut memory, mut display, mut keypad, config) = setup();
        load_opcode(&mut memory, 0xF10A); // LD V1, K

        // First step - starts waiting
        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();
        assert_eq!(cpu.state, CpuState::WaitingForKey { target_register: 1 });

        // Press a key
        keypad.press(0xB);

        // Second step - resumes
        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_v(1), 0xB);
        assert_eq!(cpu.state, CpuState::Running);
        assert_eq!(cpu.registers.get_pc(), 0x202);
    }

    // ===== Display =====

    #[test]
    fn execute_draw() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0xD121); // DRW V1, V2, 1
        cpu.registers.set_v(1, 0); // X
        cpu.registers.set_v(2, 0); // Y
        cpu.registers.set_i(0x300);
        memory.write_byte(0x300, 0x80).unwrap(); // Single pixel

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert!(display.get_pixel(0, 0));
        assert_eq!(cpu.registers.get_flag(), 0); // No collision
    }

    #[test]
    fn execute_draw_with_collision() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0xD121); // DRW V1, V2, 1
        cpu.registers.set_v(1, 0);
        cpu.registers.set_v(2, 0);
        cpu.registers.set_i(0x300);
        memory.write_byte(0x300, 0x80).unwrap();
        display.set_pixel(0, 0, true); // Pre-set pixel

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert!(!display.get_pixel(0, 0)); // XOR turned it off
        assert_eq!(cpu.registers.get_flag(), 1); // Collision!
    }

    #[test]
    fn execute_load_font() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0xF129); // LD F, V1
        cpu.registers.set_v(1, 0xA);

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        assert_eq!(cpu.registers.get_i(), Memory::font_address(0xA));
    }

    // ===== Random =====

    #[test]
    fn execute_random() {
        let (mut cpu, mut memory, mut display, keypad, config) = setup();
        load_opcode(&mut memory, 0xC1F0); // RND V1, 0xF0

        cpu.step(&mut memory, &mut display, &keypad, &config).unwrap();

        // Result should be masked to upper nibble only
        let result = cpu.registers.get_v(1);
        assert_eq!(result & 0x0F, 0); // Lower nibble should be 0
    }

    // ===== Reset =====

    #[test]
    fn reset_restores_initial_state() {
        let (mut cpu, _, _, _, _) = setup();

        // Modify state
        cpu.registers.set_pc(0x500);
        cpu.registers.set_v(5, 0xFF);
        cpu.stack.push(0x300).unwrap();
        cpu.state = CpuState::WaitingForKey { target_register: 1 };

        cpu.reset();

        assert_eq!(cpu.registers.get_pc(), 0x200);
        assert_eq!(cpu.registers.get_v(5), 0);
        assert!(cpu.stack.is_empty());
        assert_eq!(cpu.state, CpuState::Running);
    }
}
