//! Display subsystem for the CHIP-8 emulator.
//!
//! Provides a 64×32 monochrome framebuffer with XOR-based sprite drawing.

pub mod framebuffer;

pub use framebuffer::{Display, DISPLAY_WIDTH, DISPLAY_HEIGHT};
