//! Drawing helpers working in a 400-unit-wide virtual portrait screen.

use macroquad::prelude::*;

pub const W: f32 = 400.0;
pub const MIN_H: f32 = 720.0;

pub const fn hex(v: u32) -> Color {
    Color::new(
        ((v >> 16) & 0xFF) as f32 / 255.0,
        ((v >> 8) & 0xFF) as f32 / 255.0,
        (v & 0xFF) as f32 / 255.0,
        1.0,
    )
}

pub struct Theme {
    pub bg_top: Color,
    pub bg_bottom: Color,
    pub panel: Color,
    pub well: Color,
    pub cell: Color,
    pub accent: Color,
    /// Text on accent and gold buttons.
    pub on_accent: Color,
    pub gold: Color,
    pub muted: Color,
    pub text: Color,
    /// Block colors, indexed by `color - 1`.
    pub blocks: [Color; 6],
    /// App icon: left blocks, right blocks, the hovering piece. Read by
    /// tools/make_icon.py: run it after changing any theme.
    pub icon: [Color; 3],
}

pub static THEMES: [Theme; 6] = [
    // Night
    Theme {
        bg_top: hex(0x171330),
        bg_bottom: hex(0x25163C),
        panel: hex(0x30294F),
        well: hex(0x0E0C20),
        cell: hex(0x1C1837),
        accent: hex(0x33D4B3),
        on_accent: hex(0x0E0C20),
        gold: hex(0xFFCC54),
        muted: hex(0xA8A1D4),
        text: hex(0xFFFFFF),
        blocks: [hex(0xFF6B82), hex(0xFFB045), hex(0x5CDB85), hex(0x4FC2FA), hex(0x8C85FF), hex(0xED7AE6)],
        icon: [hex(0x8C85FF), hex(0x4FC2FA), hex(0xFF6B82)],
    },
    // Ocean
    Theme {
        bg_top: hex(0x0B2233),
        bg_bottom: hex(0x0F3448),
        panel: hex(0x17425A),
        well: hex(0x07182A),
        cell: hex(0x102C40),
        accent: hex(0x5BD1E8),
        on_accent: hex(0x07182A),
        gold: hex(0xFFD27A),
        muted: hex(0x93B8CC),
        text: hex(0xFFFFFF),
        blocks: [hex(0xF4978E), hex(0xF8C471), hex(0x7FD8BE), hex(0x6EC6FF), hex(0x9AA8F0), hex(0xC9A0DC)],
        icon: [hex(0x6EC6FF), hex(0x7FD8BE), hex(0xF4978E)],
    },
    // Forest
    Theme {
        bg_top: hex(0x132218),
        bg_bottom: hex(0x1E3224),
        panel: hex(0x2A4232),
        well: hex(0x0C170F),
        cell: hex(0x192B1F),
        accent: hex(0xA8D672),
        on_accent: hex(0x0C170F),
        gold: hex(0xF2C76E),
        muted: hex(0xA3BCA8),
        text: hex(0xFFFFFF),
        blocks: [hex(0xE5857B), hex(0xE9B35F), hex(0x8FC866), hex(0x66BFB0), hex(0x8FA6D8), hex(0xC793BE)],
        icon: [hex(0x8FC866), hex(0x66BFB0), hex(0xE9B35F)],
    },
    // Sunset
    Theme {
        bg_top: hex(0x2E1A2B),
        bg_bottom: hex(0x4A2433),
        panel: hex(0x5A2F42),
        well: hex(0x1F101D),
        cell: hex(0x3A2133),
        accent: hex(0xFF9E6D),
        on_accent: hex(0x2B1220),
        gold: hex(0xFFD166),
        muted: hex(0xD5ADBE),
        text: hex(0xFFFFFF),
        blocks: [hex(0xFF7A85), hex(0xFFA85C), hex(0xE9D16C), hex(0x73CFC0), hex(0x9C9CF0), hex(0xE58AC9)],
        icon: [hex(0xFF7A85), hex(0xFFA85C), hex(0x9C9CF0)],
    },
    // Graphite
    Theme {
        bg_top: hex(0x141416),
        bg_bottom: hex(0x1E1E22),
        panel: hex(0x2C2C32),
        well: hex(0x0B0B0D),
        cell: hex(0x1A1A1E),
        accent: hex(0xE8E8EC),
        on_accent: hex(0x141416),
        gold: hex(0xD9C58B),
        muted: hex(0x9A9AA4),
        text: hex(0xFFFFFF),
        blocks: [hex(0xD97B7B), hex(0xD9A86C), hex(0x8DBF8B), hex(0x7AAFD1), hex(0x9D96CF), hex(0xC98BB8)],
        icon: [hex(0x9A9AA4), hex(0x6A6A74), hex(0xD9A86C)],
    },
    // Light
    Theme {
        bg_top: hex(0xF6F3EE),
        bg_bottom: hex(0xECE7DF),
        panel: hex(0xFFFFFF),
        well: hex(0xDDD6CA),
        cell: hex(0xEDE8E0),
        accent: hex(0x2F9E8F),
        on_accent: hex(0xFFFFFF),
        gold: hex(0xB7791F),
        muted: hex(0x6F6A7D),
        text: hex(0x2B2838),
        blocks: [hex(0xEF6F7A), hex(0xF2A03D), hex(0x4DBD74), hex(0x3FA7E0), hex(0x7C74E8), hex(0xD96BD0)],
        icon: [hex(0x3FA7E0), hex(0x4DBD74), hex(0xEF6F7A)],
    },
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
    pub theme: &'static Theme,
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
        Painter { view: View::current(), theme: &THEMES[0], font, tile: tile_texture() }
    }

    fn px(&self, x: f32, y: f32) -> Vec2 {
        vec2(self.view.ox + x * self.view.scale, y * self.view.scale)
    }

    pub fn background(&self) {
        let (top, bottom) = (self.theme.bg_top, self.theme.bg_bottom);
        clear_background(top);
        let (sw, sh) = (screen_width(), screen_height());
        // One quad with colored corners: a smooth gradient without stripes.
        let corner = |x: f32, y: f32, c: Color| Vertex::new(x, y, 0.0, 0.0, 0.0, c);
        draw_mesh(&Mesh {
            vertices: vec![
                corner(0.0, 0.0, top),
                corner(sw, 0.0, top),
                corner(sw, sh, bottom),
                corner(0.0, sh, bottom),
            ],
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: None,
        });
    }

    /// Tint the whole screen.
    pub fn wash(&self, color: Color) {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), color);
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

    /// Splits text into lines no wider than `max_w`.
    pub fn wrap(&self, text: &str, size: f32, max_w: f32) -> Vec<String> {
        let width = |s: &str| measure_text(s, Some(&self.font), 64, size / 64.0).width;
        let mut lines = vec![String::new()];
        for word in text.split_whitespace() {
            let line = lines.last_mut().unwrap();
            let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if line.is_empty() || width(&longer) <= max_w {
                *line = longer;
            } else {
                lines.push(word.to_string());
            }
        }
        lines
    }

    /// Centered text. `zoom` animates it without rasterizing new glyph sizes;
    /// text wider than `max_w` is shrunk to fit.
    pub fn text(&self, text: &str, x: f32, y: f32, size: f32, color: Color, zoom: f32, max_w: f32) {
        self.aligned(text, x, y, size, color, zoom, max_w, 0.5);
    }

    /// The same, starting at `x`.
    pub fn text_left(&self, text: &str, x: f32, y: f32, size: f32, color: Color, max_w: f32) {
        self.aligned(text, x, y, size, color, 1.0, max_w, 0.0);
    }

    #[allow(clippy::too_many_arguments)]
    fn aligned(&self, text: &str, x: f32, y: f32, size: f32, color: Color, zoom: f32, max_w: f32, anchor: f32) {
        // Rasterize at the screen's real resolution: with Windows display scaling
        // one logical unit covers several pixels, and upscaled glyphs look blurry.
        let dpi = screen_dpi_scale().max(0.5);
        let px = (size * self.view.scale * dpi).round().max(1.0) as u16;
        let m = measure_text(text, Some(&self.font), px, 1.0 / dpi);
        let fit = (max_w * self.view.scale / m.width.max(1.0)).min(1.0);
        let k = fit * zoom;
        if k <= 0.01 {
            return;
        }
        let p = self.px(x, y);
        let snap = |v: f32| (v * dpi).round() / dpi;
        draw_text_ex(
            text,
            snap(p.x - m.width * k * anchor),
            // Cap height is about 0.71 of the font size.
            snap(p.y + px as f32 / dpi * 0.355 * k),
            TextParams {
                font: Some(&self.font),
                font_size: px,
                font_scale: k / dpi,
                color,
                ..Default::default()
            },
        );
    }
}
