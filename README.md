# CHIP-8 Emulator

A fully-featured CHIP-8 emulator written in Rust, implementing all 35 original opcodes with configurable quirk modes for maximum ROM compatibility.

![Breakout](breakout.png)
![Space Invaders](space_invaders.png)

## Features

- Complete implementation of all 35 CHIP-8 instructions
- Configurable CPU speed (default 700 Hz)
- Frame blending to reduce sprite flicker
- Configurable quirk modes for COSMAC VIP and modern (SCHIP) compatibility
- Scalable display window (1x to 32x)
- 184 unit tests ensuring correctness

## Building

### Prerequisites

- Rust 1.70 or later
- X11 development libraries (Linux):
  ```bash
  sudo apt install libxcursor-dev libxrandr-dev libxi-dev libx11-dev
  ```

### Compile

```bash
cargo build --release
```

The binary will be located at `target/release/chip8`.

## Usage

```bash
cargo run --release -- <ROM_FILE> [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `-s, --speed <HZ>` | CPU speed in instructions per second (default: 700) |
| `--scale <N>` | Window scale factor: 1, 2, 4, 8, 16, or 32 (default: 8) |
| `--cosmac` | Enable original COSMAC VIP quirks |

### Examples

```bash
# Run a ROM with default settings
cargo run --release -- games/breakout.ch8

# Run at higher speed with larger window
cargo run --release -- games/pong.ch8 --speed 1400 --scale 16

# Run with COSMAC VIP compatibility
cargo run --release -- games/old_game.ch8 --cosmac
```

## Controls

The CHIP-8 uses a 16-key hexadecimal keypad. This emulator maps it to your keyboard as follows:

```
Original CHIP-8          Keyboard Mapping
┌───┬───┬───┬───┐       ┌───┬───┬───┬───┐
│ 1 │ 2 │ 3 │ C │       │ 1 │ 2 │ 3 │ 4 │
├───┼───┼───┼───┤       ├───┼───┼───┼───┤
│ 4 │ 5 │ 6 │ D │  ──►  │ Q │ W │ E │ R │
├───┼───┼───┼───┤       ├───┼───┼───┼───┤
│ 7 │ 8 │ 9 │ E │       │ A │ S │ D │ F │
├───┼───┼───┼───┤       ├───┼───┼───┼───┤
│ A │ 0 │ B │ F │       │ Z │ X │ C │ V │
└───┴───┴───┴───┘       └───┴───┴───┴───┘
```

Press **Escape** to exit the emulator.

## Architecture

The emulator follows a modular architecture with clearly separated concerns:

```
src/
├── lib.rs              # Library root
├── main.rs             # GUI frontend using minifb
├── emulator.rs         # Main emulator integrating all subsystems
├── config.rs           # Configuration and quirk settings
├── memory/
│   ├── ram.rs          # 4KB RAM with font data
│   └── stack.rs        # 16-level call stack
├── cpu/
│   ├── registers.rs    # V0-VF, I, PC, timers
│   ├── opcodes.rs      # Opcode definitions and decoding
│   └── execution.rs    # Fetch-decode-execute cycle
├── display/
│   └── framebuffer.rs  # 64×32 XOR-based rendering
├── input/
│   └── keypad.rs       # 16-key state management
└── audio/
    └── buzzer.rs       # Sound timer interface
```

### Component Responsibilities

| Module | Purpose |
|--------|---------|
| `memory` | RAM access, ROM loading, font sprites, call stack |
| `cpu` | Register state, opcode decoding, instruction execution |
| `display` | Framebuffer management, sprite drawing with collision detection |
| `input` | Keypad state tracking, wait-for-key blocking |
| `audio` | Buzzer interface (currently silent; extensible) |
| `emulator` | Ties all subsystems together, manages timing |

## Design Decisions

### Test-Driven Development

The emulator was built using TDD principles with 184 unit tests covering:
- Memory read/write operations and bounds checking
- Stack push/pop with overflow/underflow detection
- All 35 opcode decode and execution paths
- Display sprite drawing and collision detection
- Keypad input handling

### Quirk Modes

CHIP-8 implementations varied across platforms. This emulator supports two modes:

| Quirk | Modern (default) | COSMAC VIP (`--cosmac`) |
|-------|------------------|-------------------------|
| **Shift** | `VX = VX >> 1` | `VX = VY >> 1` |
| **Load/Store** | I unchanged | I incremented |
| **Jump** | `JP VX, addr` | `JP V0, addr` |
| **Sprite Wrap** | Clip at edges | Wrap around |

### Frame Blending

CHIP-8 games erase sprites using XOR before redrawing them at new positions. This causes visible flicker if rendered mid-update. The emulator blends the current and previous frames, keeping pixels visible if they were on in either frame, eliminating harsh flicker.

### Error Handling

All fallible operations return `Result` types using the `thiserror` crate. Errors propagate cleanly with descriptive messages for debugging ROM compatibility issues.

## CHIP-8 Specifications

| Component | Specification |
|-----------|---------------|
| Memory | 4KB (0x000-0xFFF) |
| Program Start | 0x200 |
| General Registers | 16 × 8-bit (V0-VF) |
| Index Register | 16-bit (I) |
| Program Counter | 16-bit (PC) |
| Stack | 16 levels × 16-bit |
| Display | 64×32 pixels, monochrome |
| Input | 16-key hexadecimal keypad |
| Timers | Delay and Sound, 60Hz decrement |

### Instruction Set

The emulator implements all 35 standard CHIP-8 instructions:

| Category | Opcodes |
|----------|---------|
| Display | `00E0` (CLS), `DXYN` (DRW) |
| Flow | `00EE` (RET), `1NNN` (JP), `2NNN` (CALL), `BNNN` (JP V0) |
| Conditional | `3XNN`, `4XNN`, `5XY0`, `9XY0`, `EX9E`, `EXA1` |
| Assignment | `6XNN`, `8XY0`, `ANNN` |
| Arithmetic | `7XNN`, `8XY1`-`8XY7`, `8XYE` |
| Memory | `FX1E`, `FX33`, `FX55`, `FX65` |
| Timer | `FX07`, `FX15`, `FX18` |
| Input | `FX0A` |
| Random | `CXNN` |
| Misc | `FX29` (font), `0NNN` (SYS, ignored) |

## Running Tests

```bash
# Run all tests
cargo test

# Run tests for a specific module
cargo test cpu
cargo test memory
cargo test display

# Run with output
cargo test -- --nocapture
```

## Finding ROMs

CHIP-8 ROMs are widely available:

- [Chip8 Test Suite](https://github.com/Timendus/chip8-test-suite) - Comprehensive test ROMs
- [Chip8 ROM Archive](https://johnearnest.github.io/chip8Archive/) - Large collection of games
- [Classic ROMs](https://github.com/kripod/chip8-roms) - Pong, Breakout, Space Invaders, etc.

## License

MIT
