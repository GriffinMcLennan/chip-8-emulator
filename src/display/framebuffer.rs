//! 64×32 monochrome framebuffer for the CHIP-8 emulator.
//!
//! The CHIP-8 display is 64 pixels wide and 32 pixels tall.
//! Each pixel is either on (1) or off (0).
//! Sprites are drawn using XOR - if a pixel is already on and a sprite
//! tries to draw there, the pixel is turned off and a collision is flagged.

/// Display width in pixels.
pub const DISPLAY_WIDTH: usize = 64;

/// Display height in pixels.
pub const DISPLAY_HEIGHT: usize = 32;

/// Total number of pixels.
pub const DISPLAY_SIZE: usize = DISPLAY_WIDTH * DISPLAY_HEIGHT;

/// 64×32 monochrome display.
#[derive(Debug, Clone)]
pub struct Display {
    /// Pixel data stored as a flat array.
    /// Index = y * DISPLAY_WIDTH + x
    pixels: [bool; DISPLAY_SIZE],
}

impl Default for Display {
    fn default() -> Self {
        Self::new()
    }
}

impl Display {
    /// Create a new display with all pixels off.
    pub fn new() -> Self {
        Self {
            pixels: [false; DISPLAY_SIZE],
        }
    }

    /// Clear the display (set all pixels to off).
    pub fn clear(&mut self) {
        self.pixels = [false; DISPLAY_SIZE];
    }

    /// Get the state of a pixel at (x, y).
    ///
    /// Coordinates wrap around the screen edges.
    ///
    /// # Arguments
    ///
    /// * `x` - X coordinate (0-63, wraps)
    /// * `y` - Y coordinate (0-31, wraps)
    ///
    /// # Returns
    ///
    /// true if pixel is on, false if off.
    pub fn get_pixel(&self, x: usize, y: usize) -> bool {
        let x = x % DISPLAY_WIDTH;
        let y = y % DISPLAY_HEIGHT;
        self.pixels[y * DISPLAY_WIDTH + x]
    }

    /// Set a pixel at (x, y).
    ///
    /// Coordinates wrap around the screen edges.
    ///
    /// # Arguments
    ///
    /// * `x` - X coordinate (0-63, wraps)
    /// * `y` - Y coordinate (0-31, wraps)
    /// * `value` - true to turn on, false to turn off
    pub fn set_pixel(&mut self, x: usize, y: usize, value: bool) {
        let x = x % DISPLAY_WIDTH;
        let y = y % DISPLAY_HEIGHT;
        self.pixels[y * DISPLAY_WIDTH + x] = value;
    }

    /// Draw a sprite at (x, y) using XOR mode.
    ///
    /// Sprites are 8 pixels wide and N pixels tall, where N is the
    /// length of the sprite data. Each byte represents one row.
    ///
    /// Coordinates wrap around the screen edges.
    ///
    /// # Arguments
    ///
    /// * `x` - X coordinate for top-left corner
    /// * `y` - Y coordinate for top-left corner
    /// * `sprite` - Sprite data (1-15 bytes, one byte per row)
    /// * `wrap` - If true, sprite pixels wrap; if false, they clip at edges
    ///
    /// # Returns
    ///
    /// true if any pixel was turned from on to off (collision).
    pub fn draw_sprite(&mut self, x: usize, y: usize, sprite: &[u8], wrap: bool) -> bool {
        let mut collision = false;

        for (row, &sprite_byte) in sprite.iter().enumerate() {
            let py = if wrap {
                (y + row) % DISPLAY_HEIGHT
            } else {
                let py = y + row;
                if py >= DISPLAY_HEIGHT {
                    continue; // Clip vertically
                }
                py
            };

            // Each bit in the byte is a pixel (MSB is leftmost)
            for bit in 0..8 {
                let px = if wrap {
                    (x + bit) % DISPLAY_WIDTH
                } else {
                    let px = x + bit;
                    if px >= DISPLAY_WIDTH {
                        continue; // Clip horizontally
                    }
                    px
                };

                // Check if this bit is set in the sprite
                let sprite_pixel = (sprite_byte >> (7 - bit)) & 1 == 1;

                if sprite_pixel {
                    let index = py * DISPLAY_WIDTH + px;
                    let current = self.pixels[index];

                    // XOR the pixel
                    self.pixels[index] ^= true;

                    // Collision if pixel was on and is now off
                    if current {
                        collision = true;
                    }
                }
            }
        }

        collision
    }

    /// Get the raw pixel buffer for rendering.
    ///
    /// # Returns
    ///
    /// A reference to the internal pixel array.
    pub fn get_buffer(&self) -> &[bool; DISPLAY_SIZE] {
        &self.pixels
    }

    /// Convert display to a format suitable for minifb (u32 ARGB).
    ///
    /// # Arguments
    ///
    /// * `on_color` - Color for pixels that are on (default: white)
    /// * `off_color` - Color for pixels that are off (default: black)
    ///
    /// # Returns
    ///
    /// Vector of u32 ARGB values.
    pub fn to_argb(&self, on_color: u32, off_color: u32) -> Vec<u32> {
        self.pixels
            .iter()
            .map(|&pixel| if pixel { on_color } else { off_color })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn new_display_is_all_off() {
        let display = Display::new();
        for y in 0..DISPLAY_HEIGHT {
            for x in 0..DISPLAY_WIDTH {
                assert!(!display.get_pixel(x, y), "Pixel ({}, {}) should be off", x, y);
            }
        }
    }

    #[test]
    fn display_has_correct_dimensions() {
        assert_eq!(DISPLAY_WIDTH, 64);
        assert_eq!(DISPLAY_HEIGHT, 32);
        assert_eq!(DISPLAY_SIZE, 64 * 32);
    }

    #[test]
    fn set_and_get_pixel() {
        let mut display = Display::new();

        display.set_pixel(10, 20, true);
        assert!(display.get_pixel(10, 20));
        assert!(!display.get_pixel(10, 21)); // Adjacent pixel still off

        display.set_pixel(10, 20, false);
        assert!(!display.get_pixel(10, 20));
    }

    #[test]
    fn clear_turns_all_pixels_off() {
        let mut display = Display::new();

        // Set some pixels
        display.set_pixel(0, 0, true);
        display.set_pixel(63, 31, true);
        display.set_pixel(32, 16, true);

        display.clear();

        for y in 0..DISPLAY_HEIGHT {
            for x in 0..DISPLAY_WIDTH {
                assert!(!display.get_pixel(x, y));
            }
        }
    }

    #[test]
    fn pixel_coordinates_wrap_x() {
        let mut display = Display::new();

        display.set_pixel(64, 0, true); // Should wrap to x=0
        assert!(display.get_pixel(0, 0));

        display.set_pixel(65, 0, true); // Should wrap to x=1
        assert!(display.get_pixel(1, 0));
    }

    #[test]
    fn pixel_coordinates_wrap_y() {
        let mut display = Display::new();

        display.set_pixel(0, 32, true); // Should wrap to y=0
        assert!(display.get_pixel(0, 0));

        display.set_pixel(0, 33, true); // Should wrap to y=1
        assert!(display.get_pixel(0, 1));
    }

    #[test]
    fn draw_sprite_single_pixel() {
        let mut display = Display::new();

        // Sprite with only top-left pixel set: 0b10000000 = 0x80
        let sprite = [0x80];

        let collision = display.draw_sprite(0, 0, &sprite, true);

        assert!(!collision);
        assert!(display.get_pixel(0, 0));
        assert!(!display.get_pixel(1, 0));
    }

    #[test]
    fn draw_sprite_full_row() {
        let mut display = Display::new();

        // All 8 pixels on: 0xFF
        let sprite = [0xFF];

        display.draw_sprite(0, 0, &sprite, true);

        for x in 0..8 {
            assert!(display.get_pixel(x, 0), "Pixel ({}, 0) should be on", x);
        }
        assert!(!display.get_pixel(8, 0)); // 9th pixel should be off
    }

    #[test]
    fn draw_sprite_multi_row() {
        let mut display = Display::new();

        // 2x3 block pattern
        let sprite = [
            0xC0, // 0b11000000
            0xC0, // 0b11000000
            0xC0, // 0b11000000
        ];

        display.draw_sprite(0, 0, &sprite, true);

        // Check 2x3 block is on
        for y in 0..3 {
            for x in 0..2 {
                assert!(display.get_pixel(x, y), "Pixel ({}, {}) should be on", x, y);
            }
            assert!(!display.get_pixel(2, y)); // 3rd column should be off
        }
        assert!(!display.get_pixel(0, 3)); // 4th row should be off
    }

    #[test]
    fn draw_sprite_xor_turns_off() {
        let mut display = Display::new();

        // Set a pixel
        display.set_pixel(0, 0, true);

        // Draw sprite over it
        let sprite = [0x80];
        let collision = display.draw_sprite(0, 0, &sprite, true);

        assert!(collision, "Should detect collision");
        assert!(!display.get_pixel(0, 0), "Pixel should be turned off by XOR");
    }

    #[test]
    fn draw_sprite_xor_turns_on() {
        let mut display = Display::new();

        // Draw sprite on empty display
        let sprite = [0x80];
        let collision = display.draw_sprite(0, 0, &sprite, true);

        assert!(!collision, "No collision on empty display");
        assert!(display.get_pixel(0, 0));

        // Draw again (should turn off)
        let collision = display.draw_sprite(0, 0, &sprite, true);

        assert!(collision, "Should detect collision");
        assert!(!display.get_pixel(0, 0));
    }

    #[test]
    fn draw_sprite_collision_only_when_both_on() {
        let mut display = Display::new();

        // Set pixel at (1, 0)
        display.set_pixel(1, 0, true);

        // Draw sprite with pixel at (0, 0) only
        let sprite = [0x80]; // Only leftmost bit set
        let collision = display.draw_sprite(0, 0, &sprite, true);

        assert!(!collision, "No collision when sprite doesn't overlap existing pixel");
        assert!(display.get_pixel(0, 0)); // New pixel on
        assert!(display.get_pixel(1, 0)); // Existing pixel still on
    }

    #[test]
    fn draw_sprite_wraps_horizontally() {
        let mut display = Display::new();

        // Draw sprite at x=60 (should wrap 4 pixels around)
        let sprite = [0xFF]; // 8 pixels wide
        display.draw_sprite(60, 0, &sprite, true);

        // Pixels 60-63 should be on
        for x in 60..64 {
            assert!(display.get_pixel(x, 0), "Pixel ({}, 0) should be on", x);
        }
        // Pixels 0-3 should also be on (wrapped)
        for x in 0..4 {
            assert!(display.get_pixel(x, 0), "Pixel ({}, 0) should be on (wrapped)", x);
        }
    }

    #[test]
    fn draw_sprite_wraps_vertically() {
        let mut display = Display::new();

        // Draw sprite at y=30 (should wrap 2 rows around)
        let sprite = [0x80, 0x80, 0x80, 0x80]; // 4 rows
        display.draw_sprite(0, 30, &sprite, true);

        // Rows 30, 31 should be on
        assert!(display.get_pixel(0, 30));
        assert!(display.get_pixel(0, 31));
        // Rows 0, 1 should be on (wrapped)
        assert!(display.get_pixel(0, 0));
        assert!(display.get_pixel(0, 1));
    }

    #[test]
    fn draw_sprite_clips_horizontally_when_wrap_disabled() {
        let mut display = Display::new();

        // Draw sprite at x=60 without wrapping
        let sprite = [0xFF]; // 8 pixels wide
        display.draw_sprite(60, 0, &sprite, false);

        // Pixels 60-63 should be on
        for x in 60..64 {
            assert!(display.get_pixel(x, 0), "Pixel ({}, 0) should be on", x);
        }
        // Pixels 0-3 should be off (clipped, not wrapped)
        for x in 0..4 {
            assert!(!display.get_pixel(x, 0), "Pixel ({}, 0) should be off (clipped)", x);
        }
    }

    #[test]
    fn draw_sprite_clips_vertically_when_wrap_disabled() {
        let mut display = Display::new();

        // Draw sprite at y=30 without wrapping
        let sprite = [0x80, 0x80, 0x80, 0x80]; // 4 rows
        display.draw_sprite(0, 30, &sprite, false);

        // Rows 30, 31 should be on
        assert!(display.get_pixel(0, 30));
        assert!(display.get_pixel(0, 31));
        // Rows 0, 1 should be off (clipped)
        assert!(!display.get_pixel(0, 0));
        assert!(!display.get_pixel(0, 1));
    }

    #[test]
    fn draw_sprite_at_origin() {
        let mut display = Display::new();

        // Standard "0" character
        let zero = [0xF0, 0x90, 0x90, 0x90, 0xF0];
        display.draw_sprite(0, 0, &zero, true);

        // Check the pattern
        // Row 0: ****....  (0xF0)
        assert!(display.get_pixel(0, 0));
        assert!(display.get_pixel(1, 0));
        assert!(display.get_pixel(2, 0));
        assert!(display.get_pixel(3, 0));
        assert!(!display.get_pixel(4, 0));

        // Row 1: *..*..... (0x90)
        assert!(display.get_pixel(0, 1));
        assert!(!display.get_pixel(1, 1));
        assert!(!display.get_pixel(2, 1));
        assert!(display.get_pixel(3, 1));
    }

    #[test]
    fn get_buffer_returns_pixel_data() {
        let mut display = Display::new();
        display.set_pixel(0, 0, true);
        display.set_pixel(63, 31, true);

        let buffer = display.get_buffer();

        assert_eq!(buffer.len(), DISPLAY_SIZE);
        assert!(buffer[0]); // (0, 0)
        assert!(buffer[DISPLAY_SIZE - 1]); // (63, 31)
    }

    #[test]
    fn to_argb_converts_correctly() {
        let mut display = Display::new();
        display.set_pixel(0, 0, true);

        let on_color = 0xFFFFFFFF; // White
        let off_color = 0xFF000000; // Black
        let argb = display.to_argb(on_color, off_color);

        assert_eq!(argb.len(), DISPLAY_SIZE);
        assert_eq!(argb[0], on_color); // First pixel is on
        assert_eq!(argb[1], off_color); // Second pixel is off
    }

    #[test]
    fn default_creates_blank_display() {
        let display = Display::default();
        for y in 0..DISPLAY_HEIGHT {
            for x in 0..DISPLAY_WIDTH {
                assert!(!display.get_pixel(x, y));
            }
        }
    }

    #[test]
    fn empty_sprite_does_nothing() {
        let mut display = Display::new();
        display.set_pixel(0, 0, true);

        let empty: [u8; 0] = [];
        let collision = display.draw_sprite(0, 0, &empty, true);

        assert!(!collision);
        assert!(display.get_pixel(0, 0)); // Original pixel unchanged
    }
}
