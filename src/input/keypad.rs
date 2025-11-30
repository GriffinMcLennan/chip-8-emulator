//! 16-key hexadecimal keypad for the CHIP-8 emulator.
//!
//! The CHIP-8 has a 16-key hexadecimal keypad (0-9, A-F).
//! The original layout was:
//! ```text
//! 1 2 3 C
//! 4 5 6 D
//! 7 8 9 E
//! A 0 B F
//! ```
//!
//! Modern emulators typically map this to:
//! ```text
//! 1 2 3 4  ->  1 2 3 C
//! Q W E R  ->  4 5 6 D
//! A S D F  ->  7 8 9 E
//! Z X C V  ->  A 0 B F
//! ```

/// Number of keys on the CHIP-8 keypad.
pub const NUM_KEYS: usize = 16;

/// 16-key hexadecimal keypad state.
#[derive(Debug, Clone)]
pub struct Keypad {
    /// Key states (true = pressed, false = released).
    /// Index corresponds to key value (0x0-0xF).
    keys: [bool; NUM_KEYS],
}

impl Default for Keypad {
    fn default() -> Self {
        Self::new()
    }
}

impl Keypad {
    /// Create a new keypad with all keys released.
    pub fn new() -> Self {
        Self {
            keys: [false; NUM_KEYS],
        }
    }

    /// Check if a key is currently pressed.
    ///
    /// # Arguments
    ///
    /// * `key` - Key value (0x0-0xF)
    ///
    /// # Returns
    ///
    /// true if pressed, false if released.
    ///
    /// # Panics
    ///
    /// Panics if key >= 16.
    pub fn is_pressed(&self, key: u8) -> bool {
        self.keys[key as usize]
    }

    /// Press a key (set it to pressed state).
    ///
    /// # Arguments
    ///
    /// * `key` - Key value (0x0-0xF)
    ///
    /// # Panics
    ///
    /// Panics if key >= 16.
    pub fn press(&mut self, key: u8) {
        self.keys[key as usize] = true;
    }

    /// Release a key (set it to released state).
    ///
    /// # Arguments
    ///
    /// * `key` - Key value (0x0-0xF)
    ///
    /// # Panics
    ///
    /// Panics if key >= 16.
    pub fn release(&mut self, key: u8) {
        self.keys[key as usize] = false;
    }

    /// Set the state of a key.
    ///
    /// # Arguments
    ///
    /// * `key` - Key value (0x0-0xF)
    /// * `pressed` - true to press, false to release
    ///
    /// # Panics
    ///
    /// Panics if key >= 16.
    pub fn set_key(&mut self, key: u8, pressed: bool) {
        self.keys[key as usize] = pressed;
    }

    /// Get the first pressed key, if any.
    ///
    /// This is used by the FX0A (wait for key) instruction.
    ///
    /// # Returns
    ///
    /// Some(key) if a key is pressed, None if no keys are pressed.
    pub fn get_pressed_key(&self) -> Option<u8> {
        self.keys
            .iter()
            .position(|&pressed| pressed)
            .map(|index| index as u8)
    }

    /// Check if any key is currently pressed.
    pub fn any_pressed(&self) -> bool {
        self.keys.iter().any(|&pressed| pressed)
    }

    /// Release all keys.
    pub fn release_all(&mut self) {
        self.keys = [false; NUM_KEYS];
    }

    /// Get the raw key states.
    pub fn get_keys(&self) -> &[bool; NUM_KEYS] {
        &self.keys
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn new_keypad_has_all_keys_released() {
        let keypad = Keypad::new();
        for key in 0..NUM_KEYS as u8 {
            assert!(!keypad.is_pressed(key), "Key {} should be released", key);
        }
    }

    #[test]
    fn press_and_is_pressed() {
        let mut keypad = Keypad::new();

        keypad.press(0x5);
        assert!(keypad.is_pressed(0x5));
        assert!(!keypad.is_pressed(0x4)); // Other key still released
    }

    #[test]
    fn release_key() {
        let mut keypad = Keypad::new();

        keypad.press(0xA);
        assert!(keypad.is_pressed(0xA));

        keypad.release(0xA);
        assert!(!keypad.is_pressed(0xA));
    }

    #[test]
    fn set_key_pressed() {
        let mut keypad = Keypad::new();

        keypad.set_key(0x3, true);
        assert!(keypad.is_pressed(0x3));

        keypad.set_key(0x3, false);
        assert!(!keypad.is_pressed(0x3));
    }

    #[test]
    fn get_pressed_key_returns_first_pressed() {
        let mut keypad = Keypad::new();

        assert_eq!(keypad.get_pressed_key(), None);

        keypad.press(0x7);
        assert_eq!(keypad.get_pressed_key(), Some(0x7));

        // If multiple keys pressed, returns the lowest
        keypad.press(0xC);
        assert_eq!(keypad.get_pressed_key(), Some(0x7));

        keypad.release(0x7);
        assert_eq!(keypad.get_pressed_key(), Some(0xC));
    }

    #[test]
    fn get_pressed_key_returns_none_when_no_keys_pressed() {
        let keypad = Keypad::new();
        assert_eq!(keypad.get_pressed_key(), None);
    }

    #[test]
    fn any_pressed_returns_true_when_key_pressed() {
        let mut keypad = Keypad::new();

        assert!(!keypad.any_pressed());

        keypad.press(0xF);
        assert!(keypad.any_pressed());

        keypad.release(0xF);
        assert!(!keypad.any_pressed());
    }

    #[test]
    fn release_all_releases_all_keys() {
        let mut keypad = Keypad::new();

        keypad.press(0x0);
        keypad.press(0x5);
        keypad.press(0xA);
        keypad.press(0xF);

        keypad.release_all();

        for key in 0..NUM_KEYS as u8 {
            assert!(!keypad.is_pressed(key));
        }
    }

    #[test]
    fn multiple_keys_can_be_pressed_simultaneously() {
        let mut keypad = Keypad::new();

        keypad.press(0x0);
        keypad.press(0x5);
        keypad.press(0xF);

        assert!(keypad.is_pressed(0x0));
        assert!(keypad.is_pressed(0x5));
        assert!(keypad.is_pressed(0xF));
        assert!(!keypad.is_pressed(0x1));
    }

    #[test]
    fn all_keys_can_be_pressed() {
        let mut keypad = Keypad::new();

        for key in 0..NUM_KEYS as u8 {
            keypad.press(key);
        }

        for key in 0..NUM_KEYS as u8 {
            assert!(keypad.is_pressed(key));
        }
    }

    #[test]
    fn get_keys_returns_key_states() {
        let mut keypad = Keypad::new();
        keypad.press(0x0);
        keypad.press(0xF);

        let keys = keypad.get_keys();

        assert_eq!(keys.len(), NUM_KEYS);
        assert!(keys[0x0]);
        assert!(!keys[0x1]);
        assert!(keys[0xF]);
    }

    #[test]
    fn default_creates_keypad_with_all_released() {
        let keypad = Keypad::default();
        for key in 0..NUM_KEYS as u8 {
            assert!(!keypad.is_pressed(key));
        }
    }

    #[test]
    #[should_panic]
    fn is_pressed_panics_on_invalid_key() {
        let keypad = Keypad::new();
        keypad.is_pressed(16);
    }

    #[test]
    #[should_panic]
    fn press_panics_on_invalid_key() {
        let mut keypad = Keypad::new();
        keypad.press(16);
    }

    #[test]
    #[should_panic]
    fn release_panics_on_invalid_key() {
        let mut keypad = Keypad::new();
        keypad.release(16);
    }
}
