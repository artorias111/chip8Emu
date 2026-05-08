use chip8_core::{Chip8, HEIGHT, WIDTH};

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("usage: ascii <rom path> [steps]");
    let steps: usize = args.next().map(|s| s.parse().unwrap()).unwrap_or(1000);

    let rom = std::fs::read(&path).expect("could not read ROM file");
    let mut chip = Chip8::new();
    chip.load_rom(&rom);

    for _ in 0..steps {
        chip.step();
    }

    for y in 0..HEIGHT {
        let line: String = (0..WIDTH)
            .map(|x| if chip.display[y * WIDTH + x] { '#' } else { '.' })
            .collect();
        println!("{line}");
    }
}
