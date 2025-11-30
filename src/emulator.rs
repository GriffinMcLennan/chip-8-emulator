//! Main emulator struct that ties all subsystems together.

use std::path::Path;
use std::fs;

use thiserror::Error;

use crate::audio::{Buzzer, SilentBuzzer};
use crate::config::Config;
use crate::cpu::{Cpu, CpuError, CpuState};
use crate::display::Display;
use crate::input::Keypad;
use crate::memory::Memory;

/// Errors that can occur during emulator operation.
#[derive(Debug, Error)]
pub enum EmulatorError {
    /// CPU execution error.
    #[error("cpu error: {0}")]
    Cpu(#[from] CpuError),

    /// File I/O error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    /// ROM loading error.
    #[error("rom error: {0}")]
    Rom(#[from] crate::memory::MemoryError),
}

/// The main CHIP-8 emulator.
///
/// This struct combines all subsystems (CPU, memory, display, input, audio)
/// into a cohesive emulator that can load and execute CHIP-8 ROMs.
pub struct Emulator {
    /// Emulator configuration.
    pub config: Config,
    /// CPU (registers and stack).
    pub cpu: Cpu,
    /// System memory (4KB).
    pub memory: Memory,
    /// Display framebuffer (64x32).
    pub display: Display,
    /// Input keypad (16 keys).
    pub keypad: Keypad,
    /// Audio buzzer.
    buzzer: Box<dyn Buzzer>,
    /// Cycle counter for timing.
    cycle_count: u64,
    /// Timer accumulator for 60Hz timer updates.
    timer_accumulator: f64,
}

impl Emulator {
    /// Create a new emulator with the given configuration.
    pub fn new(config: Config) -> Self {
        Self {
            config,
            cpu: Cpu::new(),
            memory: Memory::new(),
            display: Display::new(),
            keypad: Keypad::new(),
            buzzer: Box::new(SilentBuzzer::new()),
            cycle_count: 0,
            timer_accumulator: 0.0,
        }
    }

    /// Create a new emulator with default configuration.
    pub fn with_defaults() -> Self {
        Self::new(Config::default())
    }

    /// Load a ROM from a file path.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the ROM file
    ///
    /// # Returns
    ///
    /// Ok(()) on success, or an error if the file cannot be read or ROM is too large.
    pub fn load_rom<P: AsRef<Path>>(&mut self, path: P) -> Result<(), EmulatorError> {
        let rom_data = fs::read(path)?;
        self.memory.load_rom(&rom_data)?;
        Ok(())
    }

    /// Load a ROM from raw bytes.
    ///
    /// # Arguments
    ///
    /// * `data` - Raw ROM bytes
    ///
    /// # Returns
    ///
    /// Ok(()) on success, or an error if ROM is too large.
    pub fn load_rom_bytes(&mut self, data: &[u8]) -> Result<(), EmulatorError> {
        self.memory.load_rom(data)?;
        Ok(())
    }

    /// Execute a single CPU instruction.
    ///
    /// # Returns
    ///
    /// Ok(()) on success, or an error if execution fails.
    pub fn step(&mut self) -> Result<(), EmulatorError> {
        self.cpu.step(
            &mut self.memory,
            &mut self.display,
            &self.keypad,
            &self.config,
        )?;
        self.cycle_count += 1;
        Ok(())
    }

    /// Run multiple CPU cycles.
    ///
    /// # Arguments
    ///
    /// * `cycles` - Number of cycles to execute
    ///
    /// # Returns
    ///
    /// Ok(()) on success, or an error if execution fails.
    pub fn run_cycles(&mut self, cycles: usize) -> Result<(), EmulatorError> {
        for _ in 0..cycles {
            self.step()?;
        }
        Ok(())
    }

    /// Update the timers (should be called at 60Hz).
    ///
    /// Returns true if the sound timer was active (buzzer should sound).
    pub fn tick_timers(&mut self) -> bool {
        let should_beep = self.cpu.registers.tick_timers();

        if should_beep {
            if !self.buzzer.is_playing() {
                self.buzzer.start();
            }
        } else {
            if self.buzzer.is_playing() {
                self.buzzer.stop();
            }
        }

        should_beep
    }

    /// Run a frame's worth of cycles with timer updates.
    ///
    /// This method runs approximately `cpu_speed / 60` cycles and updates timers.
    /// Should be called once per frame at 60Hz.
    ///
    /// # Returns
    ///
    /// Ok(()) on success, or an error if execution fails.
    pub fn run_frame(&mut self) -> Result<(), EmulatorError> {
        let cycles_per_frame = self.config.cpu_speed / 60;
        self.run_cycles(cycles_per_frame as usize)?;
        self.tick_timers();
        Ok(())
    }

    /// Reset the emulator to initial state.
    ///
    /// This resets the CPU, clears display, and releases all keys.
    /// Memory (including loaded ROM) is preserved.
    pub fn reset(&mut self) {
        self.cpu.reset();
        self.display.clear();
        self.keypad.release_all();
        self.buzzer.stop();
        self.cycle_count = 0;
        self.timer_accumulator = 0.0;
    }

    /// Full reset including memory.
    ///
    /// This resets everything including memory (ROM will need to be reloaded).
    pub fn hard_reset(&mut self) {
        self.reset();
        self.memory = Memory::new();
    }

    /// Check if the CPU is currently waiting for a key press.
    pub fn is_waiting_for_key(&self) -> bool {
        matches!(self.cpu.state, CpuState::WaitingForKey { .. })
    }

    /// Get the current cycle count.
    pub fn get_cycle_count(&self) -> u64 {
        self.cycle_count
    }

    /// Set a custom buzzer implementation.
    pub fn set_buzzer(&mut self, buzzer: Box<dyn Buzzer>) {
        self.buzzer = buzzer;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn new_emulator_has_correct_initial_state() {
        let emu = Emulator::with_defaults();

        assert_eq!(emu.cpu.registers.get_pc(), 0x200);
        assert_eq!(emu.cycle_count, 0);
        assert!(!emu.is_waiting_for_key());
    }

    #[test]
    fn load_rom_bytes_works() {
        let mut emu = Emulator::with_defaults();
        let rom = [0x00, 0xE0]; // CLS

        emu.load_rom_bytes(&rom).unwrap();

        assert_eq!(emu.memory.read_byte(0x200).unwrap(), 0x00);
        assert_eq!(emu.memory.read_byte(0x201).unwrap(), 0xE0);
    }

    #[test]
    fn step_executes_instruction() {
        let mut emu = Emulator::with_defaults();
        // Load: 6A42 (LD VA, 0x42)
        emu.load_rom_bytes(&[0x6A, 0x42]).unwrap();

        emu.step().unwrap();

        assert_eq!(emu.cpu.registers.get_v(0xA), 0x42);
        assert_eq!(emu.cpu.registers.get_pc(), 0x202);
        assert_eq!(emu.cycle_count, 1);
    }

    #[test]
    fn run_cycles_executes_multiple_instructions() {
        let mut emu = Emulator::with_defaults();
        // Load: 6000 6101 6202 (LD V0, 0; LD V1, 1; LD V2, 2)
        emu.load_rom_bytes(&[0x60, 0x00, 0x61, 0x01, 0x62, 0x02]).unwrap();

        emu.run_cycles(3).unwrap();

        assert_eq!(emu.cpu.registers.get_v(0), 0);
        assert_eq!(emu.cpu.registers.get_v(1), 1);
        assert_eq!(emu.cpu.registers.get_v(2), 2);
        assert_eq!(emu.cycle_count, 3);
    }

    #[test]
    fn tick_timers_decrements_delay() {
        let mut emu = Emulator::with_defaults();
        emu.cpu.registers.set_delay_timer(5);

        emu.tick_timers();

        assert_eq!(emu.cpu.registers.get_delay_timer(), 4);
    }

    #[test]
    fn tick_timers_returns_true_when_sound_active() {
        let mut emu = Emulator::with_defaults();
        emu.cpu.registers.set_sound_timer(2);

        assert!(emu.tick_timers());
        assert!(emu.tick_timers());
        assert!(!emu.tick_timers()); // Sound timer now 0
    }

    #[test]
    fn reset_preserves_memory() {
        let mut emu = Emulator::with_defaults();
        emu.load_rom_bytes(&[0x6A, 0x42]).unwrap();
        emu.step().unwrap();

        emu.reset();

        assert_eq!(emu.cpu.registers.get_pc(), 0x200);
        assert_eq!(emu.cpu.registers.get_v(0xA), 0); // Register reset
        assert_eq!(emu.memory.read_byte(0x200).unwrap(), 0x6A); // ROM preserved
    }

    #[test]
    fn hard_reset_clears_memory() {
        let mut emu = Emulator::with_defaults();
        emu.load_rom_bytes(&[0x6A, 0x42]).unwrap();

        emu.hard_reset();

        assert_eq!(emu.memory.read_byte(0x200).unwrap(), 0); // ROM cleared
    }

    #[test]
    fn is_waiting_for_key_detects_state() {
        let mut emu = Emulator::with_defaults();
        // Load: F10A (LD V1, K)
        emu.load_rom_bytes(&[0xF1, 0x0A]).unwrap();

        assert!(!emu.is_waiting_for_key());

        emu.step().unwrap();

        assert!(emu.is_waiting_for_key());
    }

    #[test]
    fn keypad_input_resumes_wait() {
        let mut emu = Emulator::with_defaults();
        // Load: F10A (LD V1, K)
        emu.load_rom_bytes(&[0xF1, 0x0A]).unwrap();

        emu.step().unwrap();
        assert!(emu.is_waiting_for_key());

        emu.keypad.press(0x5);
        emu.step().unwrap();

        assert!(!emu.is_waiting_for_key());
        assert_eq!(emu.cpu.registers.get_v(1), 0x5);
    }

    #[test]
    fn display_clear_instruction_works() {
        let mut emu = Emulator::with_defaults();
        // Load: 00E0 (CLS)
        emu.load_rom_bytes(&[0x00, 0xE0]).unwrap();

        emu.display.set_pixel(10, 10, true);
        emu.step().unwrap();

        assert!(!emu.display.get_pixel(10, 10));
    }

    #[test]
    fn run_frame_executes_correct_cycles() {
        let mut emu = Emulator::with_defaults();
        // Default speed is 700, so 700/60 ≈ 11 cycles per frame
        // Load infinite loop: 1200 (JP 0x200)
        emu.load_rom_bytes(&[0x12, 0x00]).unwrap();

        emu.run_frame().unwrap();

        assert_eq!(emu.cycle_count, 700 / 60);
    }
}
