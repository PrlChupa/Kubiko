//! The short start animation: the icon comes together as its last block drops in.
//! The layout mirrors `ITEMS` in tools/make_icon.py.

use crate::draw::{alpha, hex, Painter, W};
use macroquad::prelude::*;

pub const LENGTH: f32 = 1.5;

const CELL: f32 = 17.0;

pub fn draw(p: &Painter, t: f32) {
    let h = p.view.h;
    // Icon units are those of the 108 canvas, centered on the screen.
    let unit = 2.2;
    let at = |x: f32, y: f32| vec2(W / 2.0 + (x - 54.0) * unit, h * 0.44 + (y - 54.0) * unit);
    let square = |x: f32, y: f32, scale: f32, color: Color| {
        let c = at(x + CELL / 2.0, y + CELL / 2.0);
        let s = CELL * unit * scale;
        if s > 0.5 {
            p.rrect(Rect::new(c.x - s / 2.0, c.y - s / 2.0, s, s), 4.5 * unit * scale, color);
        }
    };
    let pop = |delay: f32| {
        let k = ((t - delay) / 0.28).clamp(0.0, 1.0) - 1.0;
        1.0 + 2.7 * k * k * k + 1.7 * k * k
    };
    let mint = hex(0x3ADBBC);
    let gold = hex(0xFFCB5E);

    square(65.5, 65.5, pop(0.0), alpha(WHITE, 0.12));
    square(25.5, 65.5, pop(0.05), mint);
    square(45.5, 65.5, pop(0.12), mint);
    square(25.5, 45.5, pop(0.2), hex(0x7C74F0));

    // The gold block falls into the empty slot, then the row lights up.
    let fall = ((t - 0.4) / 0.35).clamp(0.0, 1.0);
    let y = 38.0 + 27.5 * fall * fall;
    if t > 0.25 {
        square(65.5, y, pop(0.25), gold);
    }
    let flash = ((t - 0.75) / 0.35).clamp(0.0, 1.0);
    if flash > 0.0 && flash < 1.0 {
        for x in [25.5, 45.5, 65.5] {
            square(x, 65.5, 1.0 + 0.35 * flash, alpha(WHITE, 0.8 * (1.0 - flash)));
        }
    }
    let name = ((t - 0.7) / 0.3).clamp(0.0, 1.0);
    let c = at(54.0, 108.0);
    p.text("KUBIKO", c.x, c.y, 34.0, alpha(p.theme.text, name), 1.0, 300.0);
}
