//! Drawing helpers working in a 400-unit-wide virtual portrait screen.

use macroquad::prelude::*;

pub const W: f32 = 400.0;
pub const MIN_H: f32 = 720.0;

pub const BG_TOP: Color = Color::new(0.090, 0.075, 0.180, 1.0);
pub const BG_BOTTOM: Color = Color::new(0.145, 0.085, 0.235, 1.0);
pub const PANEL: Color = Color::new(0.190, 0.160, 0.330, 1.0);
pub const WELL: Color = Color::new(0.055, 0.045, 0.125, 1.0);
pub const CELL: Color = Color::new(0.110, 0.095, 0.215, 1.0);
pub const ACCENT: Color = Color::new(0.200, 0.830, 0.700, 1.0);
pub const GOLD: Color = Color::new(1.000, 0.800, 0.330, 1.0);
pub const MUTED: Color = Color::new(0.660, 0.630, 0.830, 1.0);

/// Block colors, indexed by `color - 1`.
pub const BLOCKS: [Color; 6] = [
    Color::new(1.000, 0.420, 0.510, 1.0), // coral
    Color::new(1.000, 0.690, 0.270, 1.0), // amber
    Color::new(0.360, 0.860, 0.520, 1.0), // mint
    Color::new(0.310, 0.760, 0.980, 1.0), // sky
    Color::new(0.550, 0.520, 1.000, 1.0), // iris
    Color::new(0.930, 0.480, 0.900, 1.0), // orchid
];

pub fn alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}

/// Screen mapping for the current frame.
#[derive(Clone, Copy)]
pub struct View {
    pub scale: f32,
    pub ox: f32,
    pub h: f32,
}

impl View {
    pub fn current() -> View {
        let (sw, sh) = (screen_width().max(1.0), screen_height().max(1.0));
        let scale = (sw / W).min(sh / MIN_H);
        View { scale, ox: (sw - W * scale) / 2.0, h: sh / scale }
    }

    pub fn pointer(&self) -> Vec2 {
        let (x, y) = mouse_position();
        vec2((x - self.ox) / self.scale, y / self.scale)
    }
}

pub struct Painter {
    pub view: View,
    font: Font,
    tile: Texture2D,
}

/// A white glossy tile with rounded corners; tinted when drawn.
fn tile_texture() -> Texture2D {
    const S: usize = 128;
    let mut bytes = vec![0u8; S * S * 4];
    // Signed distance to a rounded square.
    let sdf = |x: f32, y: f32, half: f32, r: f32| {
        let (dx, dy) = (x.abs() - (half - r), y.abs() - (half - r));
        (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() + dx.max(dy).min(0.0) - r
    };
    for py in 0..S {
        for px in 0..S {
            let (x, y) = (px as f32 + 0.5 - 64.0, py as f32 + 0.5 - 64.0);
            let outer = sdf(x, y, 63.0, 26.0);
            let mut v = 0.74; // rim
            if sdf(x, y + 5.0, 54.0, 20.0) < 0.0 {
                v = 0.93 - 0.05 * (y / 64.0); // face
            }
            if sdf(x, y + 36.0, 40.0, 40.0).max(y + 26.0) < 0.0 {
                v = 1.0; // shine
            }
            if y > 50.0 {
                v = 0.62; // lip
            }
            let i = (py * S + px) * 4;
            let c = (v * 255.0) as u8;
            bytes[i] = c;
            bytes[i + 1] = c;
            bytes[i + 2] = c;
            bytes[i + 3] = ((0.5 - outer).clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    let t = Texture2D::from_rgba8(S as u16, S as u16, &bytes);
    t.set_filter(FilterMode::Linear);
    t
}

impl Painter {
    pub fn new() -> Painter {
        let mut font = load_ttf_font_from_bytes(include_bytes!("../assets/roboto-bold.ttf"))
            .expect("bundled font is valid");
        font.set_filter(FilterMode::Linear);
        Painter { view: View::current(), font, tile: tile_texture() }
    }

    fn px(&self, x: f32, y: f32) -> Vec2 {
        vec2(self.view.ox + x * self.view.scale, y * self.view.scale)
    }

    pub fn background(&self) {
        clear_background(BG_TOP);
        let (sw, sh) = (screen_width(), screen_height());
        const BANDS: usize = 24;
        for i in 0..BANDS {
            let t = i as f32 / (BANDS - 1) as f32;
            let c = Color::new(
                BG_TOP.r + (BG_BOTTOM.r - BG_TOP.r) * t,
                BG_TOP.g + (BG_BOTTOM.g - BG_TOP.g) * t,
                BG_TOP.b + (BG_BOTTOM.b - BG_TOP.b) * t,
                1.0,
            );
            draw_rectangle(0.0, sh * i as f32 / BANDS as f32, sw, sh / BANDS as f32 + 1.0, c);
        }
    }

    pub fn dim(&self, a: f32) {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.02, 0.01, 0.06, a));
    }

    pub fn rrect(&self, r: Rect, radius: f32, color: Color) {
        let radius = radius.min(r.w / 2.0).min(r.h / 2.0).max(0.0);
        const STEPS: usize = 6;
        let corners = [
            (r.x + r.w - radius, r.y + r.h - radius, 0.0f32),
            (r.x + radius, r.y + r.h - radius, 90.0),
            (r.x + radius, r.y + radius, 180.0),
            (r.x + r.w - radius, r.y + radius, 270.0),
        ];
        let center = self.px(r.x + r.w / 2.0, r.y + r.h / 2.0);
        let mut first = None;
        let mut prev: Option<Vec2> = None;
        for (cx, cy, from) in corners {
            for s in 0..=STEPS {
                let a = (from + 90.0 * s as f32 / STEPS as f32).to_radians();
                let p = self.px(cx + radius * a.cos(), cy + radius * a.sin());
                if let Some(q) = prev {
                    draw_triangle(center, q, p, color);
                }
                first.get_or_insert(p);
                prev = Some(p);
            }
        }
        if let (Some(a), Some(b)) = (prev, first) {
            draw_triangle(center, a, b, color);
        }
    }

    /// Block tile centered at (cx, cy).
    pub fn tile(&self, cx: f32, cy: f32, size: f32, color: Color, rotation: f32) {
        if size <= 0.2 {
            return;
        }
        let p = self.px(cx - size / 2.0, cy - size / 2.0);
        draw_texture_ex(
            &self.tile,
            p.x,
            p.y,
            color,
            DrawTextureParams {
                dest_size: Some(vec2(size, size) * self.view.scale),
                rotation,
                ..Default::default()
            },
        );
    }

    pub fn circle(&self, x: f32, y: f32, r: f32, color: Color) {
        let p = self.px(x, y);
        draw_poly(p.x, p.y, 32, r * self.view.scale, 0.0, color);
    }

    pub fn line(&self, a: Vec2, b: Vec2, width: f32, color: Color) {
        let (p, q) = (self.px(a.x, a.y), self.px(b.x, b.y));
        draw_line(p.x, p.y, q.x, q.y, width * self.view.scale, color);
    }

    pub fn triangle(&self, a: Vec2, b: Vec2, c: Vec2, color: Color) {
        draw_triangle(self.px(a.x, a.y), self.px(b.x, b.y), self.px(c.x, c.y), color);
    }

    /// Centered text. `zoom` animates it without rasterizing new glyph sizes;
    /// text wider than `max_w` is shrunk to fit.
    pub fn text(&self, text: &str, x: f32, y: f32, size: f32, color: Color, zoom: f32, max_w: f32) {
        let px = (size * self.view.scale).round().max(1.0) as u16;
        let m = measure_text(text, Some(&self.font), px, 1.0);
        let fit = (max_w * self.view.scale / m.width.max(1.0)).min(1.0);
        let k = fit * zoom;
        if k <= 0.01 {
            return;
        }
        let p = self.px(x, y);
        draw_text_ex(
            text,
            p.x - m.width * k / 2.0,
            // Cap height is about 0.71 of the font size.
            p.y + px as f32 * 0.355 * k,
            TextParams { font: Some(&self.font), font_size: px, font_scale: k, color, ..Default::default() },
        );
    }
}
