# chip8Emu

A CHIP-8 emulator in Rust. A learning project, and a warm-up for a Game Boy emulator.

## Architecture

- `core/` (crate `chip8-core`): the machine. Pure logic, no I/O, no window.
  - `Chip8` holds memory, registers, stack, display, keys, timers.
  - `step()` runs one instruction: fetch 2 bytes, decode the 4 nibbles, execute with a `match`.
  - `tick_timers()` counts the timers down. Meant to be called at 60 Hz.
  - Unit-testable with no window. Reusable pattern for the Game Boy.
  - Named `chip8-core`, not `core`, because `core` is Rust's built-in library.
- `frontend/` (crate `chip8-frontend`): the outside world, using `minifb`.
  - Reads the ROM, opens a 640x320 window.
  - Each frame at 60 fps: 10 `step()` calls, 1 `tick_timers()`, draw the display.
- `roms/`: put `.ch8` files here. Git ignores them.

The core never calls the frontend. The frontend pokes `chip.keys`, calls `step()`, and reads `chip.display`.

## Run

```
cargo run -p chip8-frontend -- roms/2-ibm-logo.ch8
cargo test -p chip8-core
```

ROMs: [Timendus chip8-test-suite](https://github.com/Timendus/chip8-test-suite), `bin/` folder. Start with `2-ibm-logo.ch8`.

## Exercises

See `EXERCISES.md`.
