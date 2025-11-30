//! Audio subsystem for the CHIP-8 emulator.
//!
//! Provides a buzzer that sounds when the sound timer is non-zero.

pub mod buzzer;

pub use buzzer::{Buzzer, SilentBuzzer};
