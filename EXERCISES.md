# Exercises

How to play
- Scoreboard: `cargo test -q -p chip8-core --test exercises`. Starts at 0/31.
- One level at a time: `cargo test -q -p chip8-core --test exercises level1`.
- Each red test panics with `not implemented: opcode 0x....`. That tells you which arm to add to the `match` in `core/src/lib.rs`.
- Stuck? Open the "Fill in the blanks" box for that level. Still stuck? Ask Claude for a hint or a review.
- Debug a ROM without a window: `cargo run -q -p chip8-core --example ascii roms/foo.ch8 500` (500 = number of steps).
- The tests avoid quirky behavior on purpose. See Bonus.

## Worked example: DXYN

Read this first. It's already implemented in `draw_sprite`, so you can follow along in the code.

- What it does: draw a sprite at (VX, VY), 8 pixels wide and N rows tall. The sprite bytes start at memory[I].
  - X and Y are register numbers, not coordinates. `D01F` means "draw at (V0, V1), 15 rows".
- One byte = one row. One bit = one pixel. Most significant bit is the leftmost pixel.
  - `0xF0` = `1111 0000` = `####....`
  - Pixel `col` of a byte: `(byte >> (7 - col)) & 1`.
- XOR, not overwrite.
  - Sprite bit 1: flip the screen pixel. Sprite bit 0: leave it alone.
  - So drawing the same sprite twice in the same spot erases it.
  - That's how games animate: erase at the old spot, draw at the new one.
- Collision flag VF.
  - Set VF = 0 before drawing.
  - If any pixel goes from on to off, set VF = 1.
  - Games use this for hit detection (ball touches paddle).
- Edges.
  - The start position wraps: VX = 70 starts at x = 70 % 64 = 6.
  - The sprite body clips: pixels past the right or bottom edge are just not drawn.
- Why it's the trickiest: four separate ideas (register indirection, bit unpacking, XOR, flag) in one instruction.

Quiz. Answer in your head, then open the box.
- Q1. Blank screen. memory[I] = `0xC3`. V0 = V1 = 0. Run `D011` twice. What's on screen and what's VF after each?
- Q2. V0 = 60, V1 = 0, memory[I] = `0xFF`. Run `D011`. How many pixels are lit?
- Q3. Pixel (0, 0) is on. memory[I] = `0x7F`. Draw at (0, 0) with `D011`. What's VF?

<details><summary>Quiz answers</summary>

- Q1. After the first: `##....##`, VF = 0. After the second: blank, VF = 1.
- Q2. 4. Columns 60 to 63. The other 4 are clipped.
- Q3. VF = 0. `0x7F` = `0111 1111`, so the leftmost bit is 0 and pixel (0, 0) is never touched. Pixel (1, 0) turns on, but nothing turned off.

</details>

## Checklist

Ordered easiest to hardest. Hint after each.

- Level 1: warm-up
  - [ ] 3XNN skip if VX == NN. "Skip" means `pc += 2`. Fetch already moved past the current instruction.
  - [ ] 4XNN skip if VX != NN. 3XNN, flipped.
  - [ ] 5XY0, 9XY0 skip if VX == VY / VX != VY. Same idea with two registers.
  - [ ] 8XY0, 8XY1, 8XY2, 8XY3: copy, OR, AND, XOR. Rust has `|=`, `&=`, `^=`.
  - [ ] FX07, FX15, FX18: read delay timer, set delay timer, set sound timer. One line each.
  - [ ] FX1E: I += VX. I is `u16`, VX is `u8`, so cast.
- Level 2: control flow and randomness
  - [ ] 2NNN call: push the current pc, then jump. Push `pc`, not `pc - 2`. Why?
  - [ ] 00EE return: pop the stack into pc.
  - [ ] BNNN: jump to NNN + V0.
  - [ ] CXNN: random byte AND NN. `core` has no dependencies, so add a `rng: u32` field and roll your own (xorshift), or add the `rand` crate.
- Level 3: flags and memory
  - [ ] 8XY4 VX += VY, VF = carry. `overflowing_add` returns `(result, did_overflow)`.
  - [ ] 8XY5 VX -= VY, VF = 1 if there was NO borrow. Backwards from what you'd guess.
  - [ ] 8XY7 VX = VY - VX, same flag rule.
  - [ ] 8XY6, 8XYE shift right / left by 1, VF = the bit that fell off. Save that bit before shifting.
  - [ ] Gotcha for all of 8XY4 to 8XYE: compute into locals, write VX, then write VF last. If X is F, the flag wins.
  - [ ] FX29: I = address of the font glyph for digit VX. Each glyph is 5 bytes, starting at `FONT_START`.
  - [ ] FX33: write hundreds, tens, ones of VX to memory[I], [I+1], [I+2]. `/` and `%`.
  - [ ] FX55, FX65: copy V0 through VX (inclusive) to / from memory at I. Inclusive range in Rust is `0..=x`.
- Level 4: keyboard
  - [ ] EX9E, EXA1: skip if the key whose number is in VX is / isn't pressed.
  - [ ] FX0A: wait for a key. If none is pressed, `pc -= 2` so this instruction runs again next step.
  - [ ] Frontend: map the keyboard to `chip.keys` every frame. No test for this one. Try it with a game.
- Bonus
  - [ ] Sound: beep while `sound_timer > 0`. minifb has no audio. Print, flash the screen, or add `rodio`.
  - [ ] Quirks: 8XY6/8XYE (use VY?), FX55/FX65 (increment I?), BNNN (use VX?), 8XY1-3 (reset VF?) differ between machines. Run Timendus `5-quirks.ch8` and pick.
  - [ ] Pass Timendus `3-corax+.ch8`, `4-flags.ch8`, `5-quirks.ch8`, `6-keypad.ch8`.
  - [ ] Replace the `unimplemented!` panic with `step()` returning a `Result`. Good Rust practice for the Game Boy later.

## Fill in the blanks

Only open the one you need. Replace each `___`.

<details><summary>Level 1</summary>

```rust
(0x3, _, _, _) => if self.v[x] == ___ { self.pc += ___ },
(0x5, _, _, 0x0) => if self.v[x] == self.v[___] { self.pc += 2 },
(0x8, _, _, 0x0) => self.v[___] = self.v[___],
(0x8, _, _, 0x1) => self.v[x] ___= self.v[y],
(0xF, _, 0x0, 0x7) => self.v[x] = self.___,
(0xF, _, 0x1, 0xE) => self.i += self.v[x] as ___,
```

</details>

<details><summary>Level 2</summary>

```rust
(0x2, _, _, _) => {
    self.stack.___(self.pc);
    self.pc = ___;
}
(0x0, 0x0, 0xE, 0xE) => self.pc = self.stack.___().expect("return with empty stack"),
(0xB, _, _, _) => self.pc = ___ + self.v[0] as u16,
```

CXNN with xorshift. Add `rng: u32` to the struct and start it at any nonzero number in `new()`. Why nonzero?

```rust
(0xC, _, _, _) => {
    self.rng ^= self.rng << 13;
    self.rng ^= self.rng >> 17;
    self.rng ^= self.rng << 5;
    self.v[x] = (self.rng as ___) ___ nn;
}
```

</details>

<details><summary>Level 3</summary>

```rust
(0x8, _, _, 0x4) => {
    let (result, carried) = self.v[x].overflowing_add(self.v[y]);
    self.v[x] = result;
    self.v[0xF] = ___ as u8;
}
(0x8, _, _, 0x5) => {
    let (result, borrowed) = self.v[x].___(self.v[y]);
    self.v[x] = result;
    self.v[0xF] = ___;
}
(0x8, _, _, 0x6) => {
    let dropped_bit = self.v[x] & ___;
    self.v[x] >>= 1;
    self.v[0xF] = dropped_bit;
}
(0x8, _, _, 0xE) => {
    let dropped_bit = self.v[x] >> ___;
    self.v[x] <<= 1;
    self.v[0xF] = dropped_bit;
}
(0xF, _, 0x2, 0x9) => self.i = FONT_START as u16 + ___ * self.v[x] as u16,
(0xF, _, 0x3, 0x3) => {
    let value = self.v[x];
    let i = self.i as usize;
    self.memory[i] = value / ___;
    self.memory[i + 1] = (value / 10) % ___;
    self.memory[i + 2] = value ___ 10;
}
(0xF, _, 0x5, 0x5) => {
    for r in 0..___ {
        self.memory[self.i as usize + r] = self.v[r];
    }
}
```

</details>

<details><summary>Level 4</summary>

```rust
(0xE, _, 0x9, 0xE) => if self.keys[self.v[___] as usize] { self.pc += 2 },
(0xF, _, 0x0, 0xA) => match self.keys.iter().position(|&pressed| pressed) {
    Some(key) => self.v[x] = key as ___,
    None => self.pc ___= 2,
},
```

Frontend. The classic layout puts the 16 CHIP-8 keys on the left of a QWERTY keyboard:

```
Keyboard    CHIP-8
1 2 3 4     1 2 3 C
Q W E R     4 5 6 D
A S D F     7 8 9 E
Z X C V     A 0 B F
```

The array index is the CHIP-8 key number.

```rust
const KEYMAP: [Key; 16] = [
    Key::X,    Key::Key1, Key::Key2, Key::Key3,
    Key::Q,    Key::W,    Key::E,    Key::A,
    Key::S,    Key::D,    Key::Z,    Key::C,
    Key::Key4, Key::R,    Key::F,    Key::V,
];

for key in 0..16 {
    chip.keys[key] = window.___(KEYMAP[key]);
}
```

Where in the main loop should that go, before or after the steps?

</details>
