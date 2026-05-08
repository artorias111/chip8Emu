use chip8_core::{Chip8, HEIGHT, WIDTH};
use minifb::{Key, Window, WindowOptions};

const SCALE: usize = 10;
const STEPS_PER_FRAME: usize = 10;
const ON_COLOR: u32 = 0xFDE725;
const OFF_COLOR: u32 = 0x440154;

fn main() {
    let path = std::env::args().nth(1).expect("usage: chip8-frontend <rom path>");
    let rom = std::fs::read(&path).expect("could not read ROM file");

    let mut chip = Chip8::new();
    chip.load_rom(&rom);

    let mut window = Window::new(
        "CHIP-8",
        WIDTH * SCALE,
        HEIGHT * SCALE,
        WindowOptions::default(),
    )
    .expect("could not open window");
    window.set_target_fps(60);

    let mut buffer = vec![OFF_COLOR; WIDTH * SCALE * HEIGHT * SCALE];

    while window.is_open() && !window.is_key_down(Key::Escape) {
        for _ in 0..STEPS_PER_FRAME {
            chip.step();
        }
        chip.tick_timers();

        for y in 0..HEIGHT * SCALE {
            for x in 0..WIDTH * SCALE {
                let pixel_on = chip.display[(y / SCALE) * WIDTH + (x / SCALE)];
                buffer[y * WIDTH * SCALE + x] = if pixel_on { ON_COLOR } else { OFF_COLOR };
            }
        }

        window
            .update_with_buffer(&buffer, WIDTH * SCALE, HEIGHT * SCALE)
            .expect("could not draw frame");
    }
}
