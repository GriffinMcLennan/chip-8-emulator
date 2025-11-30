//! CHIP-8 Emulator Library
//!
//! A modular CHIP-8 emulator/interpreter implementation in Rust.
//!
//! # Architecture
//!
//! The emulator is organized into the following modules:
//! - `memory`: RAM (4KB) and call stack (16 levels)
//! - `cpu`: Registers, opcode decoding, and instruction execution
//! - `display`: 64×32 monochrome framebuffer
//! - `input`: 16-key hexadecimal keypad
//! - `audio`: Sound timer buzzer
//! - `config`: Emulator configuration and quirks
//! - `emulator`: Main emulator struct tying everything together

pub mod memory;
pub mod cpu;
pub mod display;
pub mod input;
pub mod audio;
pub mod config;
pub mod emulator;

// Re-export main types for convenience
pub use emulator::Emulator;
pub use config::Config;
