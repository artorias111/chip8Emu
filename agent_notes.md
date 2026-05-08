# Agent notes
Session 1 set up the workspace. Implemented opcodes: 00E0, 1NNN, 6XNN, 7XNN, ANNN, DXYN. IBM logo renders. User now implements the rest via `EXERCISES.md` (31 tests in `core/tests/exercises.rs`, all red at start).

---
---
[[07-05-2026]]
agent: claude

- Workspace: `core` (package `chip8-core`, since `core` clashes with Rust's std core) and `frontend` (`chip8-frontend`, minifb 0.28).
- Verified IBM logo via the `ascii` example. Output matches ROM bytes. Extra small mark right of "IBM" is part of the Timendus ROM.
- Exercise tests checked against a throwaway full implementation (31/31 pass), then deleted.
- Tests avoid quirk-dependent behavior (8XY6 VY, FX55 I increment, BNNN VX, VF reset). FX0A test passes for press or release semantics.
- Frontend colors: viridis endpoints (0x440154 off, 0xFDE725 on).
- No keyboard mapping in frontend yet. That's a user exercise.

---
