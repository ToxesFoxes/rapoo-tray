//! 32x32 tray icon: battery percent as digits on top, a charge bar below.

use crate::proto::Battery;
use tray_icon::Icon;

const S: usize = 32;

// 3x5 digit glyphs, one row per u8 (3 low bits, MSB = left).
const FONT: [[u8; 5]; 10] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 7, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 2, 2, 2],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 7],
];
const DASH: [u8; 5] = [0, 0, 7, 0, 0];

// Lightning bolt, 9x14, one row per u16 (9 low bits, MSB = left).
const BOLT: [u16; 14] = [
    0b000011110, 0b000111100, 0b000111100, 0b001111000, 0b001111000, 0b011111111, 0b011111110, 0b000111100,
    0b000111000, 0b001110000, 0b001100000, 0b011000000, 0b010000000, 0b000000000,
];

struct Canvas([u8; S * S * 4]);

impl Canvas {
    fn px(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if (0..S as i32).contains(&x) && (0..S as i32).contains(&y) {
            let i = (y as usize * S + x as usize) * 4;
            self.0[i..i + 4].copy_from_slice(&c);
        }
    }
    fn rect(&mut self, x0: i32, y0: i32, w: i32, h: i32, c: [u8; 4]) {
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                self.px(x, y, c);
            }
        }
    }
    fn glyph(&mut self, g: &[u8; 5], x0: i32, y0: i32, sc: i32, c: [u8; 4], outline: [u8; 4]) {
        // outline pass, then fill pass
        for pass in 0..2 {
            for (row, bits) in g.iter().enumerate() {
                for col in 0..3 {
                    if bits >> (2 - col) & 1 == 0 {
                        continue;
                    }
                    let (x, y) = (x0 + col * sc, y0 + row as i32 * sc);
                    if pass == 0 {
                        self.rect(x - 1, y - 1, sc + 2, sc + 2, outline);
                    } else {
                        self.rect(x, y, sc, sc, c);
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Mouse,
    Headphones,
    Gamepad,
}

pub fn render(kind: Kind, connected: bool, battery: Option<Battery>) -> Icon {
    Icon::from_rgba(rgba(kind, connected, battery), S as u32, S as u32).expect("icon")
}

pub fn rgba(kind: Kind, connected: bool, battery: Option<Battery>) -> Vec<u8> {
    let mut cv = Canvas([0; S * S * 4]);
    let white = [255, 255, 255, 255];
    let shadow = [0, 0, 0, 200];
    let gray = [150, 150, 150, 255];
    let fg = if connected { white } else { gray };

    // Headphones: headband arc + ear cups framing the digits, so the two icons differ even at 16 px.
    let headphones = kind == Kind::Headphones;
    if headphones {
        for pass in 0..2 {
            let c = if pass == 0 { shadow } else { fg };
            let grow = if pass == 0 { 1 } else { 0 };
            // band: upper half of an elliptic ring centred at (15.5, 13)
            let inside = |x: i32, y: i32, rx: f32, ry: f32| {
                let (dx, dy) = ((x as f32 - 15.5) / rx, (y as f32 - 13.0) / ry);
                dx * dx + dy * dy <= 1.0
            };
            let g = grow as f32;
            for y in 0..13 {
                for x in 0..S as i32 {
                    if inside(x, y, 15.5 + g, 13.0 + g) && !inside(x, y, 13.5 - g, 11.0 - g) {
                        cv.px(x, y, c);
                    }
                }
            }
            // cups
            cv.rect(0 - grow, 11 - grow, 4 + 2 * grow, 10 + 2 * grow, c);
            cv.rect(28 - grow, 11 - grow, 4 + 2 * grow, 10 + 2 * grow, c);
        }
    }

    // Gamepad: a solid body with two grips and dark digits on it, the inverse of the other two icons.
    let gamepad = kind == Kind::Gamepad;
    if gamepad {
        for (g, c) in [(1, shadow), (0, fg)] {
            cv.rect(4 - g, 0 - g, 7 + 2 * g, 2 + 2 * g, c); // shoulder buttons
            cv.rect(21 - g, 0 - g, 7 + 2 * g, 2 + 2 * g, c);
            cv.rect(2 - g, 2 - g, 28 + 2 * g, 16 + 2 * g, c); // body
            cv.rect(0 - g, 6 - g, 32 + 2 * g, 12 + 2 * g, c);
            cv.rect(0 - g, 17 - g, 8 + 2 * g, 4 + 2 * g, c); // grips
            cv.rect(24 - g, 17 - g, 8 + 2 * g, 4 + 2 * g, c);
        }
    }

    // digits
    let text: Vec<&[u8; 5]> = match battery {
        Some(b) if connected => b.percent.to_string().bytes().map(|d| &FONT[(d - b'0') as usize]).collect(),
        _ => vec![&DASH, &DASH],
    };
    let (sc, gap, top, bottom) = match (kind, text.len() >= 3) {
        (Kind::Mouse, true) => (3, 1, 0, 21),
        (Kind::Mouse, false) => (4, 3, 0, 21),
        (Kind::Headphones, true) => (2, 1, 7, 21),
        (Kind::Headphones, false) => (3, 2, 5, 22),
        (Kind::Gamepad, true) => (2, 2, 2, 18),
        (Kind::Gamepad, false) => (3, 3, 2, 18),
    };
    let w = text.len() as i32 * (3 * sc) + (text.len() as i32 - 1) * gap;
    let mut x = (S as i32 - w) / 2;
    let h = 5 * sc;
    let y = top + (bottom - top - h) / 2;
    let (ink, edge) = if gamepad { ([20, 20, 20, 255], fg) } else { (fg, shadow) };
    // the gamepad's level is meaningless while charging, so it gets a bolt instead of digits
    let bolt = gamepad && connected && battery.is_some_and(|b| b.charging);
    if bolt {
        for (row, bits) in BOLT.iter().enumerate() {
            for col in 0..9 {
                if bits >> (8 - col) & 1 == 1 {
                    cv.px(11 + col, 3 + row as i32, ink);
                }
            }
        }
    }
    for g in text.iter().filter(|_| !bolt) {
        cv.glyph(g, x, y, sc, ink, edge);
        x += 3 * sc + gap;
    }

    // charge bar
    let (bx, by, bw, bh) = (1, 23, 28, 8);
    cv.rect(bx - 1, by - 1, bw + 2, bh + 2, shadow);
    cv.rect(bx, by, bw, bh, gray);
    cv.rect(bx + 1, by + 1, bw - 2, bh - 2, [30, 30, 30, 255]);
    cv.rect(bx + bw, by + 2, 2, bh - 4, gray); // battery nub
    if let (true, Some(b)) = (connected, battery) {
        let color = if b.charging {
            [80, 170, 255, 255]
        } else if b.percent > 50 {
            [90, 210, 90, 255]
        } else if b.percent > 20 {
            [240, 200, 50, 255]
        } else {
            [240, 70, 60, 255]
        };
        let percent = if bolt { 100 } else { b.percent.max(1) };
        let fill = ((bw - 2) * percent as i32 + 99) / 100;
        cv.rect(bx + 1, by + 1, fill, bh - 2, color);
    }

    cv.0.to_vec()
}
