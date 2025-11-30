//! CPU subsystem for the CHIP-8 emulator.
//!
//! This module provides:
//! - `registers`: V0-VF general purpose registers, I, PC, and timers
//! - `opcodes`: Opcode definitions and decoding
//! - `execution`: Instruction execution logic

pub mod registers;
pub mod opcodes;
pub mod execution;

pub use registers::Registers;
pub use opcodes::{Opcode, DecodeError, decode};
pub use execution::{Cpu, CpuState, CpuError};
