use crate::PowerLevel;
use tray_icon::Icon;

const GLYPH_W: i64 = 8;
const GLYPH_H: i64 = 14;
const GAP: i64 = 1;
const OUTLINE: i64 = 1;
const CANVAS: i64 = 22;

const DIGITS: [[u8; 14]; 10] = [
    /* 0 */ [
    0b01111110,
    0b01111110,
    0b11000011,
    0b11000011,
    0b11000011,
    0b11000011,
    0b11000011,
    0b11000011,
    0b11000011,
    0b11000011,
    0b11000011,
    0b11000011,
    0b01111110,
    0b01111110
    ],
    /* 1 */ [
    0b00011000,
    0b00111000,
    0b00011000,
    0b00011000,
    0b00011000,
    0b00011000,
    0b00011000,
    0b00011000,
    0b00011000,
    0b00011000,
    0b00011000,
    0b00011000,
    0b01111110,
    0b01111110
    ],
    /* 2 */ [
    0b01111110,
    0b01111110,
    0b11000011,
    0b11000011,
    0b00000011,
    0b00000011,
    0b00000110,
    0b00001100,
    0b00011000,
    0b00110000,
    0b01100000,
    0b11000000,
    0b11111111,
    0b11111111
    ],
    /* 3 */ [
    0b01111110,
    0b01111110,
    0b11000011,
    0b11000011,
    0b00000011,
    0b00000011,
    0b00111110,
    0b00111110,
    0b00000011,
    0b00000011,
    0b11000011,
    0b11000011,
    0b01111110,
    0b01111110
    ],
    /* 4 */ [
    0b00001111,
    0b00001111,
    0b00011011,
    0b00110011,
    0b01100011,
    0b01100011,
    0b11000011,
    0b11111111,
    0b11111111,
    0b00000011,
    0b00000011,
    0b00000011,
    0b00000011,
    0b00000011
    ],
    /* 5 */ [
    0b11111111,
    0b11111111,
    0b11000000,
    0b11000000,
    0b11111110,
    0b11111110,
    0b00000011,
    0b00000011,
    0b00000011,
    0b00000011,
    0b00000011,
    0b11000011,
    0b01111110,
    0b01111110
    ],
    /* 6 */ [
    0b00111110,
    0b01111110,
    0b11000000,
    0b11000000,
    0b11000000,
    0b11111110,
    0b11111110,
    0b11000011,
    0b11000011,
    0b11000011,
    0b11000011,
    0b11000011,
    0b01111110,
    0b01111110
    ],
    /* 7 */ [
    0b11111111,
    0b11111111,
    0b00000011,
    0b00000011,
    0b00000110,
    0b00000110,
    0b00001100,
    0b00001100,
    0b00011000,
    0b00011000,
    0b00011000,
    0b00011000,
    0b00011000,
    0b00011000
    ],
    /* 8 */ [
    0b01111110,
    0b01111110,
    0b11000011,
    0b11000011,
    0b11000011,
    0b11000011,
    0b01111110,
    0b01111110,
    0b11000011,
    0b11000011,
    0b11000011,
    0b11000011,
    0b01111110,
    0b01111110
    ],
    /* 9 */ [
    0b01111110,
    0b01111110,
    0b11000011,
    0b11000011,
    0b11000011,
    0b11000011,
    0b01111111,
    0b01111111,
    0b00000011,
    0b00000011,
    0b00000011,
    0b00000110,
    0b00001100,
    0b00011000
    ],
];

const EXCLAM: [u8; 14] = [
    0b00011000,
    0b00011000,
    0b00011000,
    0b00011000,
    0b00011000,
    0b00011000,
    0b00011000,
    0b00011000,
    0b00011000,
    0b00011000,
    0b00000000,
    0b00000000,
    0b00011000,
    0b00011000
];

const QUESTION: [u8; 14] = [
    0b01111100,
    0b01111100,
    0b11000110,
    0b11000110,
    0b00000110,
    0b00000110,
    0b00001100,
    0b00011000,
    0b00011000,
    0b00011000,
    0b00000000,
    0b00000000,
    0b00011000,
    0b00011000
];

const LOW_COLOR: [u8; 4] = [255, 82, 82, 255];
const NORMAL_COLOR: [u8; 4] = [255, 255, 255, 255];
const OUTLINE_COLOR: [u8; 4] = [0, 0, 0, 255];

pub fn digits(value: u32, level: PowerLevel) -> Icon {
    let glyphs: Vec<&[u8; 14]> = value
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

fn build(glyphs: &[&[u8; 14]], color: [u8; 4]) -> Icon {
    let n = glyphs.len() as i64;
    let text_w = n * GLYPH_W + (n - 1) * GAP;
    let canvas_w = (text_w + 2 * OUTLINE).max(CANVAS);
    let x0 = (canvas_w - text_w) / 2;
    let y0 = (CANVAS - GLYPH_H) / 2;

    let w = canvas_w as usize;
    let h = CANVAS as usize;
    let mut on = vec![false; w * h];

    for (gi, glyph) in glyphs.iter().enumerate() {
        let gx = x0 + gi as i64 * (GLYPH_W + GAP);
        for row in 0..GLYPH_H {
            for col in 0..GLYPH_W {
                if glyph[row as usize] & (1u8 << (7 - col as u32)) != 0 {
                    let x = (gx + col) as usize;
                    let y = (y0 + row) as usize;
                    on[y * w + x] = true;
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

    Icon::from_rgba(rgba, canvas_w as u32, CANVAS as u32).expect("icon buffer is valid")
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
