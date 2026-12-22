//! The short start animation: the icon comes together as its last piece drops in.
//! The layout mirrors `BOARD` and `GAP` in tools/make_icon.py.

use crate::draw::{alpha, Painter, W};
use macroquad::prelude::*;

pub const LENGTH: f32 = 1.5;

const CELL: f32 = 46.0;
const BOARD: [&str; 4] = ["vv.c", "v..c", "v.cc", "vvcc"];
const GAP: [(f32, f32); 4] = [(2.0, 0.0), (1.0, 1.0), (2.0, 1.0), (1.0, 2.0)];

pub fn draw(p: &Painter, t: f32) {
    let h = p.view.h;
    let [left, right, piece] = p.theme.icon;
    let at = |x: f32, y: f32| vec2(W / 2.0 + (x - 2.0) * CELL, h * 0.42 + (y - 2.0) * CELL);
    let block = |x: f32, y: f32, scale: f32, color: Color| {
        let c = at(x + 0.5, y + 0.5);
        if scale > 0.02 {
            p.tile(c.x, c.y, CELL * 0.95 * scale, color, 0.0);
        }
    };
    let pop = |delay: f32| {
        let k = ((t - delay) / 0.28).clamp(0.0, 1.0) - 1.0;
        1.0 + 2.7 * k * k * k + 1.7 * k * k
    };
    let shown = (t / 0.2).clamp(0.0, 1.0);
    let c = at(0.0, 0.0);
    let (edge, side) = (6.0, 4.0 * CELL);
    p.rrect(Rect::new(c.x - edge, c.y - edge, side + 2.0 * edge, side + 2.0 * edge), 16.0, alpha(p.theme.well, shown));
    for (y, row) in BOARD.iter().enumerate() {
        for (x, c) in row.bytes().enumerate() {
            let color = match c {
                b'v' => left,
                b'c' => right,
                _ => continue,
            };
            block(x as f32, y as f32, pop(0.03 * (x + y) as f32), color);
        }
    }

    // The piece hovers, drops into its gap, and the full rows light up.
    let fall = ((t - 0.5) / 0.22).clamp(0.0, 1.0);
    let lift = 0.36 * (1.0 - fall * fall);
    for (x, y) in GAP {
        block(x + lift, y + lift, pop(0.25) * (1.0 + lift * 0.28), piece);
    }
    let flash = ((t - 0.72) / 0.35).clamp(0.0, 1.0);
    if flash > 0.0 && flash < 1.0 {
        p.rrect(Rect::new(c.x, c.y, side, side), 12.0, alpha(WHITE, 0.7 * (1.0 - flash)));
    }
    let name = ((t - 0.7) / 0.3).clamp(0.0, 1.0);
    let c = at(2.0, 5.0);
    p.text("KUBIKO", c.x, c.y, 34.0, alpha(p.theme.text, name), 1.0, 300.0);
}
