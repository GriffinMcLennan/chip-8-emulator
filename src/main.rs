//! CHIP-8 Emulator CLI
//!
//! A command-line interface for the CHIP-8 emulator.

use clap::Parser;
use std::path::PathBuf;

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
}

fn main() {
    let args = Args::parse();

    println!("CHIP-8 Emulator");
    println!("ROM: {:?}", args.rom);
    println!("Speed: {} Hz", args.speed);
    println!("COSMAC quirks: {}", args.cosmac);

    // TODO: Initialize emulator and run
}
