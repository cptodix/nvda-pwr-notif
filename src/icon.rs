use crate::PowerLevel;
use tray_icon::Icon;

const DIGIT_W: i64 = 5;
const DIGIT_H: i64 = 10;
const BLOCK: i64 = 3;
const GAP: i64 = 3;
const OUTLINE: i64 = 3;
const MARGIN: i64 = 3;

const DIGITS: [[u8; 10]; 10] = [
    /* 0 */ [
    0b01110,
    0b10001,
    0b10001,
    0b10011,
    0b10101,
    0b11001,
    0b10001,
    0b10001,
    0b10001,
    0b01110
    ],
    /* 1 */ [
    0b00100,
    0b01100,
    0b00100,
    0b00100,
    0b00100,
    0b00100,
    0b00100,
    0b00100,
    0b00100,
    0b01110
    ],
    /* 2 */ [
    0b01110,
    0b10001,
    0b00001,
    0b00001,
    0b00010,
    0b00100,
    0b01000,
    0b10000,
    0b10000,
    0b11111
    ],
    /* 3 */ [
    0b01110,
    0b10001,
    0b00001,
    0b00001,
    0b01100,
    0b00001,
    0b00001,
    0b00001,
    0b10001,
    0b01110
    ],
    /* 4 */ [
    0b00010,
    0b00110,
    0b01010,
    0b01010,
    0b10010,
    0b11111,
    0b00010,
    0b00010,
    0b00010,
    0b00010
    ],
    /* 5 */ [
    0b11111,
    0b10000,
    0b10000,
    0b10000,
    0b11110,
    0b00001,
    0b00001,
    0b00001,
    0b10001,
    0b01110
    ],
    /* 6 */ [
    0b00110,
    0b01000,
    0b10000,
    0b10000,
    0b11110,
    0b10001,
    0b10001,
    0b10001,
    0b10001,
    0b01110
    ],
    /* 7 */ [
    0b11111,
    0b00001,
    0b00010,
    0b00010,
    0b00100,
    0b00100,
    0b01000,
    0b01000,
    0b01000,
    0b01000
    ],
    /* 8 */ [
    0b01110,
    0b10001,
    0b10001,
    0b10001,
    0b01110,
    0b10001,
    0b10001,
    0b10001,
    0b10001,
    0b01110
    ],
    /* 9 */ [
    0b01110,
    0b10001,
    0b10001,
    0b10001,
    0b01111,
    0b00001,
    0b00001,
    0b00001,
    0b00010,
    0b01100
    ],
];

const EXCLAM: [u8; 10] = [
    0b00100,
    0b00100,
    0b00100,
    0b00100,
    0b00100,
    0b00100,
    0b00100,
    0b00000,
    0b00100,
    0b00100
];

const QUESTION: [u8; 10] = [
    0b01110,
    0b10001,
    0b00001,
    0b00010,
    0b00100,
    0b00100,
    0b00100,
    0b00000,
    0b00100,
    0b00100
];

const LOW_COLOR: [u8; 4] = [255, 82, 82, 255];
const NORMAL_COLOR: [u8; 4] = [255, 255, 255, 255];
const OUTLINE_COLOR: [u8; 4] = [0, 0, 0, 255];

pub fn digits(value: u32, level: PowerLevel) -> Icon {
    let glyphs: Vec<&[u8; 10]> = value
        .to_string()
        .chars()
        .map(|c| &DIGITS[(c as usize) - 48])
        .collect();
    let color = match level {
        PowerLevel::Low => LOW_COLOR,
        PowerLevel::Normal => NORMAL_COLOR,
    };
    build(&glyphs, color)
}

pub fn marker(c: char) -> Icon {
    let glyph = if c == '!' { &EXCLAM } else { &QUESTION };
    build(&[glyph], NORMAL_COLOR)
}

fn build(glyphs: &[&[u8; 10]], color: [u8; 4]) -> Icon {
    let n = glyphs.len() as i64;
    let digit_px = DIGIT_W * BLOCK;
    let text_w = n * digit_px + (n - 1) * GAP;
    let text_h = DIGIT_H * BLOCK;
    let pad = OUTLINE + MARGIN;
    let canvas_h = text_h + 2 * pad;
    let canvas_w = (text_w + 2 * pad).max(canvas_h);
    let x0 = (canvas_w - text_w) / 2;
    let y0 = (canvas_h - text_h) / 2;

    let w = canvas_w as usize;
    let h = canvas_h as usize;
    let mut on = vec![false; w * h];

    for (gi, glyph) in glyphs.iter().enumerate() {
        let gx = x0 + gi as i64 * (digit_px + GAP);
        for row in 0..DIGIT_H {
            for col in 0..DIGIT_W {
                if glyph[row as usize] & (1u8 << (4 - col as u32)) != 0 {
                    for dy in 0..BLOCK {
                        for dx in 0..BLOCK {
                            let x = (gx + col * BLOCK + dx) as usize;
                            let y = (y0 + row * BLOCK + dy) as usize;
                            on[y * w + x] = true;
                        }
                    }
                }
            }
        }
    }

    let mut rgba = vec![0u8; w * h * 4];
    for y in 0..h as i64 {
        for x in 0..w as i64 {
            let idx = (y * w as i64 + x) as usize;
            let px = &mut rgba[idx * 4..][..4];
            if on[idx] {
                px.copy_from_slice(&color);
            } else if near_glyph(&on, w, h, x, y) {
                px.copy_from_slice(&OUTLINE_COLOR);
            }
        }
    }

    Icon::from_rgba(rgba, canvas_w as u32, canvas_h as u32).expect("icon buffer is valid")
}

fn near_glyph(on: &[bool], w: usize, h: usize, x: i64, y: i64) -> bool {
    for ny in (y - OUTLINE)..=(y + OUTLINE) {
        for nx in (x - OUTLINE)..=(x + OUTLINE) {
            if nx >= 0 && ny >= 0 && (ny as usize) < h && (nx as usize) < w
                && on[ny as usize * w + nx as usize]
            {
                return true;
            }
        }
    }
    false
}
