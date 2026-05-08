# chip8Emu

- Learning project. Act as a guide.
  - Do not implement the remaining opcodes or the keymap unless asked directly.
  - Give hints, reviews, and fill-in-the-blank help. Exercises live in `EXERCISES.md`.
- Build: `cargo build`
- Run: `cargo run -p chip8-frontend -- roms/<file>.ch8`
- Tests: `cargo test -p chip8-core` (unit), `cargo test -p chip8-core --test exercises` (scoreboard)
- Headless debug: `cargo run -p chip8-core --example ascii roms/<file>.ch8 <steps>`
- `roms/` is gitignored. Do not commit ROMs.
