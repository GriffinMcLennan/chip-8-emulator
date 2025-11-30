# CHIP-8 Emulator

A CHIP-8 emulator/interpreter written in Rust.

## Building

```bash
cargo build --release
```

## Running

```bash
cargo run --release -- <ROM_FILE>
```

### Options

- `-s, --speed <HZ>`: CPU speed in instructions per second (default: 700)
- `--cosmac`: Enable original COSMAC VIP quirks

## Testing

```bash
cargo test
```

## Architecture

The emulator is organized into modular components:

- **memory**: 4KB RAM and 16-level call stack
- **cpu**: Registers, opcode decoding, and instruction execution
- **display**: 64×32 monochrome framebuffer with XOR drawing
- **input**: 16-key hexadecimal keypad
- **audio**: Sound timer buzzer
- **config**: Emulator configuration and quirks

## CHIP-8 Specifications

| Component | Specification |
|-----------|--------------|
| Memory | 4KB (0x000-0xFFF) |
| Program Start | 0x200 |
| Registers | 16 × 8-bit (V0-VF) |
| Index Register | 16-bit (I) |
| Stack | 16 levels |
| Display | 64×32 monochrome |
| Input | 16-key keypad |
| Timers | Delay and Sound (60Hz) |

## License

MIT
