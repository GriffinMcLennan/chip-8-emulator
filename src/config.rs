//! Configuration options for the CHIP-8 emulator.
//!
//! This module provides configurable quirks and settings to handle
//! differences between CHIP-8 implementations.

/// Configuration for the CHIP-8 emulator.
///
/// Different CHIP-8 implementations have varying behaviors for certain
/// instructions. This struct allows configuring these "quirks" for
/// compatibility with different ROMs.
#[derive(Debug, Clone)]
pub struct Config {
    /// Instructions per second (default: 700).
    pub cpu_speed: u32,

    /// 8XY6/8XYE shift quirk.
    ///
    /// - `false` (modern/default): Shift VX in place, ignore VY
    /// - `true` (original): Shift VY and store result in VX
    pub shift_quirk: bool,

    /// FX55/FX65 load/store quirk.
    ///
    /// - `false` (modern/default): I is unchanged after operation
    /// - `true` (original): I is incremented by X + 1 after operation
    pub load_store_quirk: bool,

    /// BNNN jump quirk.
    ///
    /// - `false` (default): Jump to NNN + V0
    /// - `true` (SUPER-CHIP): Jump to XNN + VX
    pub jump_quirk: bool,

    /// Sprite wrapping behavior.
    ///
    /// - `true` (default): Sprites wrap around screen edges
    /// - `false`: Sprites are clipped at screen edges
    pub wrap_sprites: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            cpu_speed: 700,
            shift_quirk: false,
            load_store_quirk: false,
            jump_quirk: false,
            wrap_sprites: true,
        }
    }
}

impl Config {
    /// Create a new configuration with default (modern) settings.
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a configuration matching original COSMAC VIP behavior.
    pub fn cosmac_vip() -> Self {
        Self {
            cpu_speed: 700,
            shift_quirk: true,
            load_store_quirk: true,
            jump_quirk: false,
            wrap_sprites: true,
        }
    }
}
