//! Memory subsystem for the CHIP-8 emulator.
//!
//! This module provides:
//! - `ram`: 4KB of addressable memory
//! - `stack`: 16-level call stack for subroutine returns

pub mod ram;
pub mod stack;

pub use ram::{Memory, MemoryError, FONT_START, MEMORY_SIZE, PROGRAM_START};
pub use stack::{Stack, StackError};
