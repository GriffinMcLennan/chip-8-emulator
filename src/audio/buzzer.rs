//! Sound buzzer for the CHIP-8 emulator.

/// Trait for sound output.
///
/// Implementations of this trait handle the actual audio output
/// when the sound timer is active.
pub trait Buzzer {
    /// Start playing the buzzer tone.
    fn start(&mut self);

    /// Stop playing the buzzer tone.
    fn stop(&mut self);

    /// Check if the buzzer is currently playing.
    fn is_playing(&self) -> bool;
}

/// A no-op buzzer that produces no sound.
///
/// Used when audio is disabled or unavailable.
#[derive(Debug, Default)]
pub struct SilentBuzzer {
    playing: bool,
}

impl SilentBuzzer {
    /// Create a new silent buzzer.
    pub fn new() -> Self {
        Self::default()
    }
}

impl Buzzer for SilentBuzzer {
    fn start(&mut self) {
        self.playing = true;
    }

    fn stop(&mut self) {
        self.playing = false;
    }

    fn is_playing(&self) -> bool {
        self.playing
    }
}
