//! CHIP-8 Emulator CLI
//!
//! A command-line interface for the CHIP-8 emulator.

use chip_8_emulator::{Config, Emulator};
use clap::Parser;
use minifb::{Key, Scale, Window, WindowOptions};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// CHIP-8 Emulator
#[derive(Parser, Debug)]
#[command(name = "chip8")]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path to the ROM file to load
    #[arg(value_name = "ROM")]
    rom: PathBuf,

    /// CPU speed in instructions per second (default: 700)
    #[arg(short, long, default_value_t = 700)]
    speed: u32,

    /// Enable original COSMAC VIP quirks
    #[arg(long)]
    cosmac: bool,

    /// Window scale factor (default: 10)
    #[arg(long, default_value_t = 10)]
    scale: usize,
}

/// Map minifb keys to CHIP-8 keypad values.
/// Layout:
/// 1 2 3 4  ->  1 2 3 C
/// Q W E R  ->  4 5 6 D
/// A S D F  ->  7 8 9 E
/// Z X C V  ->  A 0 B F
fn map_key(key: Key) -> Option<u8> {
    match key {
        Key::Key1 => Some(0x1),
        Key::Key2 => Some(0x2),
        Key::Key3 => Some(0x3),
        Key::Key4 => Some(0xC),
        Key::Q => Some(0x4),
        Key::W => Some(0x5),
        Key::E => Some(0x6),
        Key::R => Some(0xD),
        Key::A => Some(0x7),
        Key::S => Some(0x8),
        Key::D => Some(0x9),
        Key::F => Some(0xE),
        Key::Z => Some(0xA),
        Key::X => Some(0x0),
        Key::C => Some(0xB),
        Key::V => Some(0xF),
        _ => None,
    }
}

const DISPLAY_WIDTH: usize = 64;
const DISPLAY_HEIGHT: usize = 32;

fn main() {
    let args = Args::parse();

    // Create configuration
    let config = if args.cosmac {
        Config {
            cpu_speed: args.speed,
            shift_quirk: false,
            load_store_quirk: false,
            jump_quirk: false,
            wrap_sprites: true,
        }
    } else {
        Config {
            cpu_speed: args.speed,
            ..Config::default()
        }
    };

    // Create emulator and load ROM
    let mut emulator = Emulator::new(config);
    if let Err(e) = emulator.load_rom(&args.rom) {
        eprintln!("Error loading ROM: {}", e);
        std::process::exit(1);
    }

    println!("Loaded ROM: {:?}", args.rom);

    // Determine window scale
    let scale = match args.scale {
        1 => Scale::X1,
        2 => Scale::X2,
        4 => Scale::X4,
        8 => Scale::X8,
        16 => Scale::X16,
        32 => Scale::X32,
        _ => Scale::X8,
    };

    // Create window
    let mut window = Window::new(
        "CHIP-8 Emulator",
        DISPLAY_WIDTH,
        DISPLAY_HEIGHT,
        WindowOptions {
            scale,
            ..WindowOptions::default()
        },
    )
    .expect("Failed to create window");

    // Limit update rate to ~60 FPS
    window.limit_update_rate(Some(Duration::from_micros(16600)));

    // Frame buffer for minifb (ARGB format)
    let mut buffer: Vec<u32> = vec![0; DISPLAY_WIDTH * DISPLAY_HEIGHT];

    // Previous frame for blending (reduces flicker)
    let mut prev_frame: Vec<bool> = vec![false; DISPLAY_WIDTH * DISPLAY_HEIGHT];

    let frame_duration = Duration::from_secs_f64(1.0 / 60.0);
    let mut last_frame = Instant::now();

    // Main loop
    while window.is_open() && !window.is_key_down(Key::Escape) {
        let now = Instant::now();

        // Update input state
        emulator.keypad.release_all();
        for key in window.get_keys() {
            if let Some(chip8_key) = map_key(key) {
                emulator.keypad.press(chip8_key);
            }
        }

        // Run frame if enough time has passed
        if now.duration_since(last_frame) >= frame_duration {
            last_frame = now;

            // Execute cycles for this frame
            if let Err(e) = emulator.run_frame() {
                eprintln!("Emulator error: {}", e);
                break;
            }

            // Update display buffer with frame blending to reduce flicker
            for y in 0..DISPLAY_HEIGHT {
                for x in 0..DISPLAY_WIDTH {
                    let idx = y * DISPLAY_WIDTH + x;
                    let current = emulator.display.get_pixel(x, y);
                    let prev = prev_frame[idx];

                    // Blend: pixel is on if it's on now OR was on last frame
                    let blended = current || prev;
                    buffer[idx] = if blended { 0x00FF00 } else { 0x000000 };

                    prev_frame[idx] = current;
                }
            }

            // Update window
            window
                .update_with_buffer(&buffer, DISPLAY_WIDTH, DISPLAY_HEIGHT)
                .expect("Failed to update window");
        } else {
            // Just poll events without updating display
            window.update();
        }
    }
}
