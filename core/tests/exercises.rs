use chip8_core::Chip8;

fn run(program: &[u8], steps: usize) -> Chip8 {
    let mut chip = Chip8::new();
    chip.load_rom(program);
    for _ in 0..steps {
        chip.step();
    }
    chip
}

// Level 1: skips, logic, timers

#[test]
fn level1_3xnn_skips_when_equal() {
    let chip = run(&[0x60, 0x05, 0x30, 0x05, 0x61, 0x01, 0x62, 0x02], 3);
    assert_eq!(chip.v[1], 0, "6101 should have been skipped");
    assert_eq!(chip.v[2], 2);
}

#[test]
fn level1_3xnn_does_not_skip_when_different() {
    let chip = run(&[0x60, 0x05, 0x30, 0x06, 0x61, 0x01], 3);
    assert_eq!(chip.v[1], 1);
}

#[test]
fn level1_4xnn_skips_when_different() {
    let chip = run(&[0x60, 0x05, 0x40, 0x06, 0x61, 0x01, 0x62, 0x02], 3);
    assert_eq!(chip.v[1], 0, "6101 should have been skipped");
    assert_eq!(chip.v[2], 2);
}

#[test]
fn level1_5xy0_skips_when_registers_equal() {
    let chip = run(&[0x60, 0x07, 0x61, 0x07, 0x50, 0x10, 0x62, 0x01, 0x63, 0x01], 4);
    assert_eq!(chip.v[2], 0, "6201 should have been skipped");
    assert_eq!(chip.v[3], 1);
}

#[test]
fn level1_9xy0_skips_when_registers_differ() {
    let chip = run(&[0x60, 0x07, 0x61, 0x08, 0x90, 0x10, 0x62, 0x01, 0x63, 0x01], 4);
    assert_eq!(chip.v[2], 0, "6201 should have been skipped");
    assert_eq!(chip.v[3], 1);
}

#[test]
fn level1_8xy0_copies() {
    let chip = run(&[0x61, 0x2A, 0x80, 0x10], 2);
    assert_eq!(chip.v[0], 0x2A);
}

#[test]
fn level1_8xy1_or() {
    let chip = run(&[0x60, 0b1100, 0x61, 0b1010, 0x80, 0x11], 3);
    assert_eq!(chip.v[0], 0b1110);
}

#[test]
fn level1_8xy2_and() {
    let chip = run(&[0x60, 0b1100, 0x61, 0b1010, 0x80, 0x12], 3);
    assert_eq!(chip.v[0], 0b1000);
}

#[test]
fn level1_8xy3_xor() {
    let chip = run(&[0x60, 0b1100, 0x61, 0b1010, 0x80, 0x13], 3);
    assert_eq!(chip.v[0], 0b0110);
}

#[test]
fn level1_fx15_fx07_delay_timer_round_trip() {
    let mut chip = run(&[0x60, 0x0A, 0xF0, 0x15, 0xF1, 0x07], 2);
    assert_eq!(chip.delay_timer, 0x0A);
    chip.tick_timers();
    chip.tick_timers();
    chip.step();
    assert_eq!(chip.v[1], 0x08);
}

#[test]
fn level1_fx18_sets_sound_timer() {
    let chip = run(&[0x60, 0x0A, 0xF0, 0x18], 2);
    assert_eq!(chip.sound_timer, 0x0A);
}

#[test]
fn level1_fx1e_adds_to_index() {
    let chip = run(&[0xA1, 0x00, 0x60, 0x05, 0xF0, 0x1E], 3);
    assert_eq!(chip.i, 0x105);
}

// Level 2: subroutines, jumps, randomness

#[test]
fn level2_2nnn_and_00ee_call_and_return() {
    let program = [
        0x22, 0x06, // 200: call 206
        0x6B, 0x07, // 202: VB = 7
        0x12, 0x04, // 204: loop forever
        0x6A, 0x05, // 206: VA = 5
        0x00, 0xEE, // 208: return
    ];
    let mut chip = run(&program, 1);
    assert_eq!(chip.pc, 0x206, "call should jump to NNN");
    chip.step();
    chip.step();
    assert_eq!(chip.pc, 0x202, "return should land just after the call");
    chip.step();
    assert_eq!(chip.v[0xA], 5);
    assert_eq!(chip.v[0xB], 7);
}

#[test]
fn level2_nested_calls_return_in_order() {
    let program = [
        0x22, 0x04, // 200: call 204
        0x12, 0x02, // 202: loop forever
        0x22, 0x08, // 204: call 208
        0x00, 0xEE, // 206: return
        0x00, 0xEE, // 208: return
    ];
    let chip = run(&program, 4);
    assert_eq!(chip.pc, 0x202);
}

#[test]
fn level2_bnnn_jumps_with_offset() {
    let chip = run(&[0x60, 0x10, 0x63, 0x10, 0xB3, 0x00], 3);
    assert_eq!(chip.pc, 0x310);
}

#[test]
fn level2_cxnn_masks_with_nn() {
    let mut chip = Chip8::new();
    chip.load_rom(&[0xC0, 0x00, 0xC1, 0x0F, 0x12, 0x02]);
    chip.v[0] = 0xAA;
    chip.step();
    chip.step();
    assert_eq!(chip.v[0], 0, "anything AND 0x00 is 0");
    assert_eq!(chip.v[1] & 0xF0, 0, "AND 0x0F must clear the top nibble");
}

#[test]
fn level2_cxnn_is_actually_random() {
    let mut chip = Chip8::new();
    chip.load_rom(&[0xC0, 0xFF, 0x12, 0x00]);
    let mut seen = std::collections::HashSet::new();
    for _ in 0..50 {
        chip.step();
        seen.insert(chip.v[0]);
        chip.step();
    }
    assert!(seen.len() > 10, "only got {} distinct values in 50 rolls", seen.len());
}

// Level 3: arithmetic flags, shifts, memory

#[test]
fn level3_8xy4_add_with_carry() {
    let chip = run(&[0x60, 0xFF, 0x61, 0x02, 0x80, 0x14], 3);
    assert_eq!(chip.v[0], 0x01);
    assert_eq!(chip.v[0xF], 1);
}

#[test]
fn level3_8xy4_add_without_carry() {
    let chip = run(&[0x60, 0x10, 0x61, 0x02, 0x6F, 0x01, 0x80, 0x14], 4);
    assert_eq!(chip.v[0], 0x12);
    assert_eq!(chip.v[0xF], 0, "VF must be cleared when there is no carry");
}

#[test]
fn level3_8xy5_subtract() {
    let chip = run(&[0x60, 0x05, 0x61, 0x03, 0x80, 0x15], 3);
    assert_eq!(chip.v[0], 0x02);
    assert_eq!(chip.v[0xF], 1, "VF = 1 means NO borrow");
}

#[test]
fn level3_8xy5_subtract_with_borrow() {
    let chip = run(&[0x60, 0x03, 0x61, 0x05, 0x80, 0x15], 3);
    assert_eq!(chip.v[0], 0xFE);
    assert_eq!(chip.v[0xF], 0);
}

#[test]
fn level3_8xy7_reverse_subtract() {
    let chip = run(&[0x60, 0x03, 0x61, 0x05, 0x80, 0x17], 3);
    assert_eq!(chip.v[0], 0x02);
    assert_eq!(chip.v[0xF], 1);
}

#[test]
fn level3_8xy6_shift_right() {
    let chip = run(&[0x60, 0x05, 0x61, 0x05, 0x80, 0x16], 3);
    assert_eq!(chip.v[0], 0x02);
    assert_eq!(chip.v[0xF], 1, "VF gets the bit that fell off");
}

#[test]
fn level3_8xye_shift_left() {
    let chip = run(&[0x60, 0x81, 0x61, 0x81, 0x80, 0x1E], 3);
    assert_eq!(chip.v[0], 0x02);
    assert_eq!(chip.v[0xF], 1, "VF gets the bit that fell off");
}

#[test]
fn level3_fx29_points_at_font_digit() {
    let chip = run(&[0x60, 0x0A, 0xF0, 0x29], 2);
    let i = chip.i as usize;
    assert_eq!(&chip.memory[i..i + 5], &[0xF0, 0x90, 0xF0, 0x90, 0x90], "should be the sprite for 'A'");
}

#[test]
fn level3_fx33_bcd() {
    let chip = run(&[0x60, 234, 0xA3, 0x00, 0xF0, 0x33], 3);
    assert_eq!(&chip.memory[0x300..0x303], &[2, 3, 4]);
}

#[test]
fn level3_fx55_stores_v0_through_vx_inclusive() {
    let chip = run(&[0x60, 0x11, 0x61, 0x22, 0x62, 0x33, 0x63, 0x44, 0xA3, 0x00, 0xF2, 0x55], 6);
    assert_eq!(&chip.memory[0x300..0x304], &[0x11, 0x22, 0x33, 0x00], "V3 must not be stored");
}

#[test]
fn level3_fx65_loads_v0_through_vx_inclusive() {
    let mut chip = Chip8::new();
    chip.memory[0x300..0x304].copy_from_slice(&[0x11, 0x22, 0x33, 0x44]);
    chip.load_rom(&[0xA3, 0x00, 0xF2, 0x65]);
    chip.step();
    chip.step();
    assert_eq!(&chip.v[0..4], &[0x11, 0x22, 0x33, 0x00], "V3 must not be loaded");
}

// Level 4: keyboard

#[test]
fn level4_ex9e_skips_if_key_pressed() {
    let mut chip = Chip8::new();
    chip.load_rom(&[0x60, 0x07, 0xE0, 0x9E, 0x61, 0x01, 0x62, 0x01]);
    chip.keys[7] = true;
    for _ in 0..3 {
        chip.step();
    }
    assert_eq!(chip.v[1], 0, "6101 should have been skipped");
    assert_eq!(chip.v[2], 1);
}

#[test]
fn level4_exa1_skips_if_key_not_pressed() {
    let mut chip = Chip8::new();
    chip.load_rom(&[0x60, 0x07, 0xE0, 0xA1, 0x61, 0x01, 0x62, 0x01]);
    for _ in 0..3 {
        chip.step();
    }
    assert_eq!(chip.v[1], 0, "6101 should have been skipped");
    assert_eq!(chip.v[2], 1);
}

#[test]
fn level4_fx0a_waits_for_a_key() {
    let mut chip = Chip8::new();
    chip.load_rom(&[0xF0, 0x0A, 0x12, 0x02]);

    chip.step();
    chip.step();
    assert_eq!(chip.pc, 0x200, "no key pressed, so we should still be waiting");

    chip.keys[5] = true;
    chip.step();
    chip.keys[5] = false;
    chip.step();
    assert_eq!(chip.v[0], 5);
    assert_eq!(chip.pc, 0x202);
}
