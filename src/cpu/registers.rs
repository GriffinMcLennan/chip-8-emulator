//! CPU registers for the CHIP-8 emulator.
//!
//! The CHIP-8 CPU has:
//! - 16 general-purpose 8-bit registers (V0-VF)
//! - One 16-bit index register (I)
//! - One 16-bit program counter (PC)
//! - Two 8-bit timers (delay and sound)

use crate::memory::PROGRAM_START;

/// Number of general-purpose registers.
pub const NUM_REGISTERS: usize = 16;

/// Index of the flag register (VF).
pub const FLAG_REGISTER: usize = 0xF;

/// CPU registers for the CHIP-8.
#[derive(Debug, Clone)]
pub struct Registers {
    /// General-purpose 8-bit registers V0-VF.
    /// VF is used as a flag register by some instructions.
    v: [u8; NUM_REGISTERS],

    /// 16-bit index register, used to store memory addresses.
    i: u16,

    /// 16-bit program counter.
    pc: u16,

    /// 8-bit delay timer. Decrements at 60Hz when non-zero.
    delay_timer: u8,

    /// 8-bit sound timer. Decrements at 60Hz when non-zero.
    /// A beep sounds while this timer is non-zero.
    sound_timer: u8,
}

impl Default for Registers {
    fn default() -> Self {
        Self::new()
    }
}

impl Registers {
    /// Create a new Registers instance with default initial values.
    ///
    /// PC is initialized to PROGRAM_START (0x200).
    /// All other registers are initialized to 0.
    pub fn new() -> Self {
        Self {
            v: [0; NUM_REGISTERS],
            i: 0,
            pc: PROGRAM_START,
            delay_timer: 0,
            sound_timer: 0,
        }
    }

    /// Get the value of a general-purpose register.
    ///
    /// # Arguments
    ///
    /// * `index` - Register index (0-15 for V0-VF)
    ///
    /// # Panics
    ///
    /// Panics if index >= 16.
    pub fn get_v(&self, index: usize) -> u8 {
        self.v[index]
    }

    /// Set the value of a general-purpose register.
    ///
    /// # Arguments
    ///
    /// * `index` - Register index (0-15 for V0-VF)
    /// * `value` - The value to set
    ///
    /// # Panics
    ///
    /// Panics if index >= 16.
    pub fn set_v(&mut self, index: usize, value: u8) {
        self.v[index] = value;
    }

    /// Get the flag register (VF).
    pub fn get_flag(&self) -> u8 {
        self.v[FLAG_REGISTER]
    }

    /// Set the flag register (VF).
    pub fn set_flag(&mut self, value: u8) {
        self.v[FLAG_REGISTER] = value;
    }

    /// Get the index register (I).
    pub fn get_i(&self) -> u16 {
        self.i
    }

    /// Set the index register (I).
    pub fn set_i(&mut self, value: u16) {
        self.i = value;
    }

    /// Get the program counter (PC).
    pub fn get_pc(&self) -> u16 {
        self.pc
    }

    /// Set the program counter (PC).
    pub fn set_pc(&mut self, value: u16) {
        self.pc = value;
    }

    /// Increment the program counter by 2 (one instruction).
    pub fn increment_pc(&mut self) {
        self.pc = self.pc.wrapping_add(2);
    }

    /// Get the delay timer.
    pub fn get_delay_timer(&self) -> u8 {
        self.delay_timer
    }

    /// Set the delay timer.
    pub fn set_delay_timer(&mut self, value: u8) {
        self.delay_timer = value;
    }

    /// Get the sound timer.
    pub fn get_sound_timer(&self) -> u8 {
        self.sound_timer
    }

    /// Set the sound timer.
    pub fn set_sound_timer(&mut self, value: u8) {
        self.sound_timer = value;
    }

    /// Tick the timers (decrement if non-zero).
    ///
    /// This should be called at 60Hz.
    /// Returns true if the sound timer was non-zero (buzzer should sound).
    pub fn tick_timers(&mut self) -> bool {
        if self.delay_timer > 0 {
            self.delay_timer -= 1;
        }

        let should_beep = self.sound_timer > 0;
        if self.sound_timer > 0 {
            self.sound_timer -= 1;
        }

        should_beep
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn new_registers_have_correct_initial_values() {
        let regs = Registers::new();

        // All V registers should be 0
        for i in 0..NUM_REGISTERS {
            assert_eq!(regs.get_v(i), 0, "V{:X} should be 0", i);
        }

        // I should be 0
        assert_eq!(regs.get_i(), 0);

        // PC should be PROGRAM_START (0x200)
        assert_eq!(regs.get_pc(), PROGRAM_START);
        assert_eq!(regs.get_pc(), 0x200);

        // Timers should be 0
        assert_eq!(regs.get_delay_timer(), 0);
        assert_eq!(regs.get_sound_timer(), 0);
    }

    #[test]
    fn set_and_get_v_registers() {
        let mut regs = Registers::new();

        // Test each V register
        for i in 0..NUM_REGISTERS {
            let value = (i * 17) as u8; // Different value for each
            regs.set_v(i, value);
            assert_eq!(regs.get_v(i), value);
        }
    }

    #[test]
    fn v_registers_are_independent() {
        let mut regs = Registers::new();

        regs.set_v(0, 0xAA);
        regs.set_v(5, 0xBB);
        regs.set_v(15, 0xCC);

        assert_eq!(regs.get_v(0), 0xAA);
        assert_eq!(regs.get_v(5), 0xBB);
        assert_eq!(regs.get_v(15), 0xCC);

        // Other registers should still be 0
        assert_eq!(regs.get_v(1), 0);
        assert_eq!(regs.get_v(14), 0);
    }

    #[test]
    fn flag_register_is_vf() {
        let mut regs = Registers::new();

        regs.set_flag(1);
        assert_eq!(regs.get_flag(), 1);
        assert_eq!(regs.get_v(0xF), 1);

        regs.set_v(0xF, 0);
        assert_eq!(regs.get_flag(), 0);
    }

    #[test]
    fn set_and_get_i_register() {
        let mut regs = Registers::new();

        regs.set_i(0x123);
        assert_eq!(regs.get_i(), 0x123);

        regs.set_i(0xFFF);
        assert_eq!(regs.get_i(), 0xFFF);
    }

    #[test]
    fn set_and_get_pc() {
        let mut regs = Registers::new();

        assert_eq!(regs.get_pc(), PROGRAM_START);

        regs.set_pc(0x300);
        assert_eq!(regs.get_pc(), 0x300);
    }

    #[test]
    fn increment_pc() {
        let mut regs = Registers::new();

        assert_eq!(regs.get_pc(), 0x200);

        regs.increment_pc();
        assert_eq!(regs.get_pc(), 0x202);

        regs.increment_pc();
        assert_eq!(regs.get_pc(), 0x204);
    }

    #[test]
    fn increment_pc_wraps() {
        let mut regs = Registers::new();

        regs.set_pc(0xFFFE);
        regs.increment_pc();
        assert_eq!(regs.get_pc(), 0x0000);
    }

    #[test]
    fn set_and_get_delay_timer() {
        let mut regs = Registers::new();

        regs.set_delay_timer(60);
        assert_eq!(regs.get_delay_timer(), 60);
    }

    #[test]
    fn set_and_get_sound_timer() {
        let mut regs = Registers::new();

        regs.set_sound_timer(30);
        assert_eq!(regs.get_sound_timer(), 30);
    }

    #[test]
    fn tick_timers_decrements_delay_timer() {
        let mut regs = Registers::new();
        regs.set_delay_timer(5);

        regs.tick_timers();
        assert_eq!(regs.get_delay_timer(), 4);

        regs.tick_timers();
        assert_eq!(regs.get_delay_timer(), 3);
    }

    #[test]
    fn tick_timers_decrements_sound_timer() {
        let mut regs = Registers::new();
        regs.set_sound_timer(5);

        regs.tick_timers();
        assert_eq!(regs.get_sound_timer(), 4);

        regs.tick_timers();
        assert_eq!(regs.get_sound_timer(), 3);
    }

    #[test]
    fn tick_timers_does_not_decrement_below_zero() {
        let mut regs = Registers::new();
        regs.set_delay_timer(1);
        regs.set_sound_timer(1);

        regs.tick_timers();
        assert_eq!(regs.get_delay_timer(), 0);
        assert_eq!(regs.get_sound_timer(), 0);

        // Another tick should keep them at 0
        regs.tick_timers();
        assert_eq!(regs.get_delay_timer(), 0);
        assert_eq!(regs.get_sound_timer(), 0);
    }

    #[test]
    fn tick_timers_returns_true_when_sound_timer_nonzero() {
        let mut regs = Registers::new();
        regs.set_sound_timer(2);

        assert!(regs.tick_timers()); // Timer was 2, now 1
        assert!(regs.tick_timers()); // Timer was 1, now 0
        assert!(!regs.tick_timers()); // Timer was 0, still 0
    }

    #[test]
    fn tick_timers_returns_false_when_only_delay_timer_set() {
        let mut regs = Registers::new();
        regs.set_delay_timer(5);

        assert!(!regs.tick_timers());
        assert_eq!(regs.get_delay_timer(), 4);
    }

    #[test]
    fn default_creates_same_as_new() {
        let new_regs = Registers::new();
        let default_regs = Registers::default();

        assert_eq!(new_regs.get_pc(), default_regs.get_pc());
        assert_eq!(new_regs.get_i(), default_regs.get_i());
        for i in 0..NUM_REGISTERS {
            assert_eq!(new_regs.get_v(i), default_regs.get_v(i));
        }
    }

    #[test]
    #[should_panic]
    fn get_v_panics_on_invalid_index() {
        let regs = Registers::new();
        regs.get_v(16); // Should panic
    }

    #[test]
    #[should_panic]
    fn set_v_panics_on_invalid_index() {
        let mut regs = Registers::new();
        regs.set_v(16, 0); // Should panic
    }
}
