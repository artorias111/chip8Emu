pub const WIDTH: usize = 64;
pub const HEIGHT: usize = 32;

const ROM_START: usize = 0x200;
const FONT_START: usize = 0x050;

const FONT: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

pub struct Chip8 {
    pub memory: [u8; 4096],
    pub v: [u8; 16],
    pub i: u16,
    pub pc: u16,
    pub stack: Vec<u16>,
    pub display: [bool; WIDTH * HEIGHT],
    pub keys: [bool; 16],
    pub delay_timer: u8,
    pub sound_timer: u8,
}

impl Chip8 {
    pub fn new() -> Self {
        let mut memory = [0; 4096];
        memory[FONT_START..FONT_START + FONT.len()].copy_from_slice(&FONT);

        Chip8 {
            memory,
            v: [0; 16],
            i: 0,
            pc: ROM_START as u16,
            stack: Vec::new(),
            display: [false; WIDTH * HEIGHT],
            keys: [false; 16],
            delay_timer: 0,
            sound_timer: 0,
        }
    }

    pub fn load_rom(&mut self, rom: &[u8]) {
        let end = ROM_START + rom.len();
        assert!(end <= self.memory.len(), "ROM too big: {} bytes", rom.len());
        self.memory[ROM_START..end].copy_from_slice(rom);
    }

    pub fn tick_timers(&mut self) {
        if self.delay_timer > 0 {
            self.delay_timer -= 1;
        }
        if self.sound_timer > 0 {
            self.sound_timer -= 1;
        }
    }

    pub fn step(&mut self) {
        let opcode = self.fetch();
        self.execute(opcode);
    }

    fn fetch(&mut self) -> u16 {
        let hi = self.memory[self.pc as usize] as u16;
        let lo = self.memory[self.pc as usize + 1] as u16;
        self.pc += 2;
        (hi << 8) | lo
    }

    fn execute(&mut self, opcode: u16) {
        let nibbles = (
            (opcode >> 12) as u8,
            ((opcode >> 8) & 0xF) as u8,
            ((opcode >> 4) & 0xF) as u8,
            (opcode & 0xF) as u8,
        );
        let x = nibbles.1 as usize;
        let y = nibbles.2 as usize;
        let n = nibbles.3;
        let nn = (opcode & 0xFF) as u8;
        let nnn = opcode & 0xFFF;

        match nibbles {
            (0x0, 0x0, 0xE, 0x0) => self.display = [false; WIDTH * HEIGHT],
            (0x1, _, _, _) => self.pc = nnn,
            (0x6, _, _, _) => self.v[x] = nn,
            (0x7, _, _, _) => self.v[x] = self.v[x].wrapping_add(nn),
            (0xA, _, _, _) => self.i = nnn,
            (0xD, _, _, _) => self.draw_sprite(x, y, n),
            _ => unimplemented!("opcode {:#06X} at PC {:#05X}", opcode, self.pc - 2),
        }
    }

    fn draw_sprite(&mut self, x: usize, y: usize, height: u8) {
        let start_x = self.v[x] as usize % WIDTH;
        let start_y = self.v[y] as usize % HEIGHT;
        self.v[0xF] = 0;

        for row in 0..height as usize {
            let py = start_y + row;
            if py >= HEIGHT {
                break;
            }
            let sprite_byte = self.memory[self.i as usize + row];

            for col in 0..8 {
                let px = start_x + col;
                if px >= WIDTH {
                    break;
                }
                let sprite_pixel_on = (sprite_byte >> (7 - col)) & 1 == 1;
                if !sprite_pixel_on {
                    continue;
                }
                let index = py * WIDTH + px;
                if self.display[index] {
                    self.v[0xF] = 1;
                }
                self.display[index] = !self.display[index];
            }
        }
    }
}

impl Default for Chip8 {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(program: &[u8], steps: usize) -> Chip8 {
        let mut chip = Chip8::new();
        chip.load_rom(program);
        for _ in 0..steps {
            chip.step();
        }
        chip
    }

    #[test]
    fn font_is_loaded() {
        let chip = Chip8::new();
        assert_eq!(chip.memory[FONT_START], 0xF0);
        assert_eq!(chip.memory[FONT_START + 79], 0x80);
    }

    #[test]
    fn op_6xnn_sets_register() {
        let chip = run(&[0x6A, 0x42], 1);
        assert_eq!(chip.v[0xA], 0x42);
    }

    #[test]
    fn op_7xnn_adds_and_wraps_without_touching_vf() {
        let chip = run(&[0x63, 0xFF, 0x73, 0x02], 2);
        assert_eq!(chip.v[3], 0x01);
        assert_eq!(chip.v[0xF], 0);
    }

    #[test]
    fn op_annn_sets_index() {
        let chip = run(&[0xA1, 0x23], 1);
        assert_eq!(chip.i, 0x123);
    }

    #[test]
    fn op_1nnn_jumps() {
        let chip = run(&[0x13, 0x00], 1);
        assert_eq!(chip.pc, 0x300);
    }

    #[test]
    fn op_00e0_clears_screen() {
        let mut chip = Chip8::new();
        chip.display = [true; WIDTH * HEIGHT];
        chip.load_rom(&[0x00, 0xE0]);
        chip.step();
        assert!(chip.display.iter().all(|&p| !p));
    }

    #[test]
    fn op_dxyn_draws_then_erases_with_collision() {
        // I = font "0", V0 = V1 = 0, draw 5 rows twice
        let program = [0xA0, 0x50, 0xD0, 0x15, 0xD0, 0x15];
        let mut chip = Chip8::new();
        chip.load_rom(&program);

        chip.step();
        chip.step();
        assert!(chip.display[0]);
        assert_eq!(chip.v[0xF], 0);

        chip.step();
        assert!(chip.display.iter().all(|&p| !p));
        assert_eq!(chip.v[0xF], 1);
    }

    #[test]
    fn op_dxyn_clips_at_right_edge() {
        let mut chip = Chip8::new();
        chip.memory[0x300] = 0xFF;
        chip.load_rom(&[0x60, 62, 0x61, 0, 0xA3, 0x00, 0xD0, 0x11]);
        for _ in 0..4 {
            chip.step();
        }
        let lit: usize = chip.display.iter().filter(|&&p| p).count();
        assert_eq!(lit, 2);
    }
}
