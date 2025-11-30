//! Main emulator struct that ties all subsystems together.

use crate::config::Config;

/// The main CHIP-8 emulator.
///
/// This struct combines all subsystems (CPU, memory, display, input, audio)
/// into a cohesive emulator that can load and execute CHIP-8 ROMs.
pub struct Emulator {
    /// Emulator configuration.
    pub config: Config,
    // TODO: Add subsystem fields
}

impl Emulator {
    /// Create a new emulator with the given configuration.
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// Create a new emulator with default configuration.
    pub fn with_defaults() -> Self {
        Self::new(Config::default())
    }
}
