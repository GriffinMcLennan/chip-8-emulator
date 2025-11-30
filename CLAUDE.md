# CLAUDE.md

This file provides guidance for Claude Code when working on the CHIP-8 emulator project.

## Project Overview

A CHIP-8 emulator written in Rust following TDD principles. The emulator implements all 35 standard CHIP-8 opcodes with configurable quirk modes for compatibility with different ROMs.

## Build Commands

```bash
# Build the project
cargo build

# Build with audio support (requires ALSA development libraries on Linux)
cargo build --features audio

# Run tests
cargo test

# Run a specific test module
cargo test memory
cargo test cpu
cargo test display
cargo test input
cargo test emulator

# Run with verbose output
cargo test -- --nocapture

# Build release
cargo build --release
```

## Architecture

```
src/
├── lib.rs           # Library root, re-exports public API
├── main.rs          # CLI entry point
├── config.rs        # Configuration struct with quirk settings
├── emulator.rs      # Main Emulator struct integrating all subsystems
├── memory/
│   ├── mod.rs       # Memory module exports
│   ├── ram.rs       # 4KB RAM with font data and ROM loading
│   └── stack.rs     # 16-level call stack
├── cpu/
│   ├── mod.rs       # CPU module exports
│   ├── registers.rs # V0-VF, I, PC, SP, delay/sound timers
│   ├── opcodes.rs   # Opcode enum and decode function
│   └── execution.rs # Cpu struct with fetch-decode-execute cycle
├── display/
│   ├── mod.rs       # Display module exports
│   └── framebuffer.rs # 64x32 monochrome display with XOR drawing
├── input/
│   ├── mod.rs       # Input module exports
│   └── keypad.rs    # 16-key hexadecimal keypad state
└── audio/
    ├── mod.rs       # Audio module exports
    └── buzzer.rs    # Buzzer trait and SilentBuzzer implementation
```

## Key Patterns

### Error Handling
- Uses `thiserror` for error enums
- Each module has its own error type
- Errors propagate up via `Result<T, Error>`

### Testing
- TDD approach: write failing test, implement, refactor
- Tests use `pretty_assertions` for clear diffs
- Each module has comprehensive unit tests (184 total)
- Tests cover both success and error cases

### Memory Layout
- Total: 4KB (0x000-0xFFF)
- 0x000-0x1FF: Reserved (font data at 0x050-0x09F)
- 0x200-0xFFF: Program space (ROM loaded at 0x200)

### Opcodes
All 35 standard CHIP-8 opcodes implemented in `src/cpu/opcodes.rs`:
- System: 00E0 (CLS), 00EE (RET), 0NNN (SYS - ignored)
- Flow: 1NNN (JP), 2NNN (CALL), BNNN (JP V0)
- Skip: 3XNN, 4XNN, 5XY0, 9XY0, EX9E, EXA1
- Load: 6XNN, 8XY0, ANNN, FX07, FX0A, FX15, FX18, FX29, FX33, FX55, FX65
- Math: 7XNN, 8XY1-8XY7, 8XYE
- Random: CXNN
- Display: DXYN
- BCD/Memory: FX1E, FX33, FX55, FX65

## Configuration

Located in `src/config.rs`:

```rust
Config {
    cpu_speed: 700,        // Instructions per second
    shift_quirk: true,     // 8XY6/8XYE: VX = VX >> 1 (modern) vs VX = VY >> 1 (original)
    load_store_quirk: true,// FX55/FX65: I unchanged (modern) vs I += X + 1 (original)
    jump_quirk: true,      // BNNN: JP VX, addr (modern) vs JP V0, addr (original)
    wrap_sprites: false,   // Sprites wrap around screen edges
}
```

Default is "modern" (SCHIP) behavior. Set all quirks to `false` for COSMAC VIP behavior.

## Implementation Notes

### CPU State Machine
- `CpuState::Running`: Normal execution
- `CpuState::WaitingForKey { register }`: Blocked on FX0A instruction

### Display
- 64x32 pixels, monochrome
- Sprites drawn with XOR (VF set on collision)
- Sprite wrapping configurable via `wrap_sprites`

### Timers
- Delay and sound timers decrement at 60Hz
- Sound plays while sound timer > 0
- Timer tick handled by `Emulator::tick_timers()`

### Input
- 16 keys (0x0-0xF)
- Original layout mapped to QWERTY (1234/QWER/ASDF/ZXCV)
- FX0A blocks until key press

## Adding Features

1. Write failing tests first
2. Implement minimal code to pass
3. Refactor if needed
4. Run full test suite before committing

## Common Tasks

### Adding a new opcode variant
1. Add variant to `Opcode` enum in `opcodes.rs`
2. Update `decode()` function
3. Add execution in `execution.rs` `execute()` method
4. Write tests for decode and execution

### Modifying quirk behavior
1. Add field to `Config` struct
2. Pass config to execution function
3. Use config field in opcode execution
4. Test both quirk modes
