//! The promo film: real games replayed by the real engine, frame by frame.
use super::*;
use std::io::Write;
use std::process::{Child, Command, Stdio};

const FW: f32 = 1080.0;
const FH: f32 = 1920.0;
const FPS: f32 = 60.0;
const LENGTH: f32 = 20.0;
type Step = (usize, usize, usize);

struct Clip {
    from: f32,
    seed: u64,
    /// Moves made before the clip begins.
    skip: usize,
    steps: &'static [Step],
    /// When each following move lands.
    drops: &'static [f32],
}

const CLIPS: [Clip; 4] = [
    Clip { from: 0.0, seed: 6389, skip: 10, drops: &[1.0, 2.0, 3.0],
        steps: &[(0,5,6),(2,5,3),(1,3,6),(0,3,3),(2,2,0),(1,0,3),(0,2,4),(2,0,0),(1,2,0),(2,1,4),(0,5,0),(1,2,3),(0,5,3)] },
    Clip { from: 4.0, seed: 3236, skip: 9, drops: &[5.0, 6.0, 7.0],
        steps: &[(0,0,0),(1,0,2),(2,3,0),(2,0,5),(0,5,5),(1,3,2),(1,6,2),(2,0,2),(0,4,3),(0,3,2),(2,4,0),(1,5,0)] },
    Clip { from: 8.0, seed: 5151, skip: 59,
        drops: &[8.5, 9.0, 9.5, 10.0, 10.5, 11.0, 11.5, 12.0, 12.5, 13.0, 13.5, 14.0, 14.5],
        steps: &[(1,0,0),(0,0,2),(2,3,2),(1,1,5),(0,0,5),(2,0,4),(0,2,5),(1,5,5),(2,6,4),(0,4,2),(1,3,1),(2,0,1),(2,0,3),(0,4,0),(1,2,0),(1,0,1),(2,6,1),(0,5,1),(2,5,5),(1,0,0),(0,5,0),(2,3,1),(0,5,0),(1,0,0),(0,5,4),(1,0,5),(2,2,1),(2,1,1),(1,5,0),(0,2,0),(2,0,0),(1,4,2),(0,0,0),(2,0,5),(1,0,0),(0,1,2),(2,1,5),(0,1,0),(1,3,2),(1,4,0),(2,5,2),(0,5,1),(0,0,2),(1,5,2),(2,3,0),(1,0,0),(0,5,0),(2,6,0),(0,5,3),(2,0,4),(1,6,4),(0,0,0),(1,2,0),(2,2,3),(2,5,1),(0,5,0),(1,4,0),(1,5,2),(0,0,5),(2,5,5),(0,4,5),(1,4,1),(2,4,6),(1,0,7),(0,6,5),(2,3,5),(2,0,5),(0,0,6),(1,2,6),(2,5,5),(0,0,5),(1,5,0),(1,0,0)] },
    Clip { from: 15.0, seed: 3136, skip: 25, drops: &[15.5],
        steps: &[(1,0,6),(0,0,3),(2,6,5),(0,0,0),(1,5,6),(2,0,6),(1,6,0),(2,7,0),(0,4,0),(1,2,4),(2,2,1),(0,0,2),(1,1,3),(0,4,5),(2,4,3),(2,6,6),(1,6,0),(0,0,0),(0,6,3),(2,3,0),(1,1,2),(1,6,4),(2,3,2),(0,0,3),(0,0,0),(1,6,0)] },
];

/// (from, to, line)
const LINES: [(f32, f32, &str); 5] = [
    (-1.0, 3.95, "Здесь нельзя проиграть"),
    (4.05, 7.95, "Каждая фигура подойдёт"),
    (8.05, 11.95, "Комбо всё больше"),
    (12.05, 14.95, "Шесть тем на выбор"),
    (15.05, 16.3, "Без рекламы"),
];

/// New colors spread over the picture from the piece that has just landed.
const THEMES_AT: [(f32, usize); 6] = [(12.0, 1), (12.5, 2), (13.0, 3), (13.5, 4), (14.0, 5), (14.5, 0)];
const OUTRO: f32 = 16.1;
/// The piece in the start animation lands 0.72 s in: exactly on 17.0.
const LOGO: f32 = 16.28;

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

/// Camera center and zoom, in game units.
fn camera(t: f32) -> (f32, f32, f32) {
    let wide = (200.0, 392.0, 1.0);
    let keys: &[(f32, f32, (f32, f32, f32))] = &[
        // from, to, view
        (-1.0, 0.0, (200.0, 380.0, 1.07)),
        (1.12, 2.0, wide),
        (4.0, 4.0, (200.0, 400.0, 0.92)),
        (4.02, 4.6, wide),
        (8.0, 11.6, (200.0, 384.0, 1.05)),
        (11.95, 12.4, wide),
        (15.0, 15.0, (200.0, 400.0, 0.94)),
        (15.02, 15.5, (200.0, 380.0, 1.07)),
    ];
    let mut v = keys[0].2;
    for &(a, b, to) in keys {
        if t >= b {
            v = to;
        } else if t > a {
            let k = smooth((t - a) / (b - a));
            v = (mix(v.0, to.0, k), mix(v.1, to.1, k), mix(v.2, to.2, k));
        }
    }
    v
}

fn target() -> RenderTarget {
    let t = render_target_ex(FW as u32, FH as u32, RenderTargetParams { sample_count: 4, depth: false });
    t.texture.set_filter(FilterMode::Linear);
    t
}

fn look(at: &RenderTarget, cx: f32, cy: f32, zoom: f32) {
    let s = FW / W;
    set_camera(&Camera2D {
        target: vec2(cx * s, cy * s),
        zoom: vec2(2.0 / FW, 2.0 / FH) * zoom,
        render_target: Some(at.clone()),
        ..Default::default()
    });
}

const MID: (f32, f32) = (200.0, FH / FW * 200.0);

impl App {
    fn caption(&self, t: f32) {
        let th = self.painter.theme;
        for (from, to, line) in LINES {
            if t < from || t >= to {
                continue;
            }
            // Words arrive one after another, already in their places.
            let out = ((to - t) / 0.12).clamp(0.0, 1.0);
            let words: Vec<&str> = line.split(' ').collect();
            let size = 31.0;
            let total = self.painter.width(line, size);
            let mut x = W / 2.0 - total / 2.0;
            for (i, word) in words.iter().enumerate() {
                let k = ease_out((t - from - i as f32 * 0.09) / 0.22);
                let color = alpha(th.text, k * out);
                self.painter.text_left(word, x + (1.0 - k) * 10.0, 66.0, size, color, 400.0);
                x += self.painter.width(&format!("{word} "), size);
            }
        }
    }

    fn scene(&mut self, at: &RenderTarget, theme: usize, t: f32, p: Vec2, touch: f32) {
        self.painter.theme = &THEMES[theme];
        look(at, MID.0, MID.1, 1.0);
        self.painter.background();
        let (x, y, z) = camera(t);
        look(at, x, y, z);
        self.play_screen(p);
        if touch > 0.0 {
            let c = self.painter.theme.text;
            self.painter.circle(p.x, p.y, 17.0 + 6.0 * (1.0 - touch), alpha(c, 0.22 * touch));
            self.painter.circle(p.x, p.y, 11.0, alpha(c, 0.45 * touch));
        }
        look(at, MID.0, MID.1, 1.0);
        self.caption(t);
    }

    fn logo_scene(&mut self, at: &RenderTarget, t: f32) {
        self.painter.theme = &THEMES[0];
        look(at, MID.0, MID.1, 1.0);
        self.painter.background();
        // The start animation of the game itself, larger.
        look(at, 200.0, 367.0, 1.4);
        if t > LOGO {
            splash::draw(&self.painter, t - LOGO);
        }
        look(at, MID.0, MID.1, 1.0);
        let th = self.painter.theme;
        let show = |from: f32| ease_out((t - from) / 0.3);
        let k = show(17.5);
        self.painter.text("Спокойная головоломка", 200.0, 546.0 + 6.0 * (1.0 - k), 24.0, alpha(th.muted, k), 1.0, 360.0);
        let k = show(18.0);
        self.painter.text("Windows и Android", 200.0, 590.0 + 6.0 * (1.0 - k), 20.0, alpha(th.accent, k), 1.0, 360.0);
    }

    pub async fn film(&mut self) {
        let (base, over, out) = (target(), target(), target());
        self.settings.sounds = 0.0;
        self.settings.vibration = false;
        self.settings.lang = LANGS.iter().position(|l| l.code == "ru").unwrap();
        self.splash = None;
        self.screen = Screen::Play;
        self.fx = Rng(20_26);
        self.painter.view = View { scale: FW / W, ox: 0.0, h: FH / FW * W };
        let l = Layout::new(self.painter.view.h);
        let stills: Vec<usize> = std::env::var("STILLS").unwrap_or_default().split(',').filter_map(|s| s.parse().ok()).collect();
        let mut encoder: Option<Child> = stills.is_empty().then(|| {
            Command::new("ffmpeg")
                .args(["-y", "-v", "error", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", "1080x1920", "-r", "60", "-i", "-"])
                .args(["-vf", "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p", "-c:v", "libx264", "-preset", "medium", "-crf", "15"])
                .args(["-color_primaries", "bt709", "-color_trc", "bt709", "-colorspace", "bt709", "-color_range", "tv"])
                .arg(std::env::var("OUT").unwrap())
                .stdin(Stdio::piped())
                .spawn()
                .unwrap()
        });
        let mut log = String::new();
        let (mut clip, mut next) = (usize::MAX, 0usize);
        let mut theme = 0;
        // Center of the spreading colors, when it began, what comes.
        let mut wave: Option<(Vec2, f32, usize)> = None;
        let mut pointer = Vec2::ZERO;
        let mut lifted = -9.0;
        let dt = 1.0 / FPS;
        for frame in 0..(LENGTH * FPS) as usize {
            let t = frame as f32 / FPS;
            self.age = t + 1.0;
            self.deal_age += dt;
            let now = CLIPS.iter().rposition(|c| t >= c.from).unwrap();
            if now != clip {
                clip = now;
                next = 0;
                let c = &CLIPS[clip];
                self.game = Game::new(c.seed);
                for s in &c.steps[..c.skip] {
                    self.game.place(s.0, s.1, s.2).unwrap();
                }
                self.clear_effects();
                self.drag = None;
                self.shown_score = self.game.score as f32;
                self.deal_age = 9.0;
                lifted = -9.0;
            }
            let c = &CLIPS[clip];
            // Drag the next piece so that it lands exactly on its time.
            if let (Some(&(slot, x, y)), Some(&drop)) = (c.steps.get(c.skip + next), c.drops.get(next)) {
                let before = if next == 0 { c.from - 1.0 } else { c.drops[next - 1] };
                let hold = (drop - before - 0.1).min(0.75);
                let start = drop - hold;
                let piece = self.game.tray[slot].unwrap();
                let (pw, ph) = piece.size();
                let from = l.slot_center(slot) + vec2(0.0, 12.0);
                let to = vec2(
                    l.board.x + (x as f32 + pw as f32 / 2.0) * l.cell,
                    l.board.y + (y as f32 + ph as f32) * l.cell + 40.0,
                );
                if t >= start && t < drop {
                    if self.drag.is_none() {
                        self.drag = Some(Drag { slot, lift: ((t - start) / 0.1).min(1.0) });
                        log += &format!("{{\"t\":{:.4},\"kind\":\"pick\"}}\n", start.max(0.0));
                    }
                    let k = smooth((t - start - 0.03) / (hold * 0.86 - 0.03));
                    pointer = from.lerp(to, k) + vec2((k * 3.14).sin() * 14.0, 0.0);
                    lifted = t;
                } else if t >= drop && self.drag.is_some() {
                    pointer = to;
                    lifted = t;
                    self.painter.theme = &THEMES[theme];
                    let center = vec2(to.x, to.y - 40.0 - ph as f32 * l.cell / 2.0);
                    self.drag = None;
                    let before = self.game.mask().count_ones();
                    self.drop_piece(slot, Some((x, y)), center, &l);
                    let lines = self.bursts.len();
                    log += &format!("{{\"t\":{t:.4},\"kind\":\"drop\",\"cleared\":{lines},\"combo\":{},\"cells\":{before}}}\n", self.game.combo);
                    if let Some(&(_, to)) = THEMES_AT.iter().find(|w| (w.0 - t).abs() < 0.01) {
                        wave = Some((center - vec2(0.0, 36.0), t, to));
                    }
                    next += 1;
                }
            }
            self.update_effects(dt);
            let touch = if self.drag.is_some() { 1.0 } else { 1.0 - ((t - lifted) / 0.12).clamp(0.0, 1.0) };

            if t >= OUTRO && wave.is_none_or(|w| w.2 != 9) {
                wave = Some((vec2(200.0, 330.0), OUTRO, 9));
            }
            let current = wave;
            let spread = move |cx: f32, cy: f32| {
                current.map_or(0.0, |(c, t0, _)| ((t - t0 - 0.02 - vec2(cx, cy).distance(c) / 2300.0) / 0.17).clamp(0.0, 1.0))
            };
            const CELL: f32 = 40.0;
            let done = wave.is_some() && [(0.0, 0.0), (400.0, 0.0), (0.0, 720.0), (400.0, 720.0)].iter().all(|c| spread(c.0, c.1) >= 1.0);
            if done {
                let to = wave.unwrap().2;
                if to != 9 {
                    theme = to;
                    wave = None;
                }
            }
            let logo = wave.is_some_and(|w| w.2 == 9);
            if !(logo && done) {
                self.scene(&base, theme, t, pointer, touch);
            }
            match wave {
                Some((_, _, 9)) => self.logo_scene(&over, t),
                Some((_, _, to)) => self.scene(&over, to, t, pointer, touch),
                None => {}
            }
            look(&out, MID.0, MID.1, 1.0);
            let whole = |tex: &Texture2D| draw_texture_ex(tex, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(FW, FH)), ..Default::default() });
            if logo && done {
                whole(&over.texture);
            } else {
                whole(&base.texture);
                if wave.is_some() {
                    let s = FW / W;
                    for gy in 0..18 {
                        for gx in 0..10 {
                            let (cx, cy) = ((gx as f32 + 0.5) * CELL, (gy as f32 + 0.5) * CELL);
                            let k = ease_out(spread(cx, cy));
                            if k <= 0.0 {
                                continue;
                            }
                            let side = CELL * k + if k > 0.99 { 0.0 } else { 0.0 };
                            let r = Rect::new((cx - side / 2.0) * s, (cy - side / 2.0) * s, side * s, side * s);
                            draw_texture_ex(&over.texture, r.x, r.y, WHITE, DrawTextureParams { dest_size: Some(vec2(r.w, r.h)), source: Some(r), ..Default::default() });
                        }
                    }
                }
            }
            set_default_camera();
            if stills.contains(&frame) || encoder.is_some() {
                let image = out.texture.get_texture_data();
                match &mut encoder {
                    Some(e) => e.stdin.as_mut().unwrap().write_all(&image.bytes).unwrap(),
                    None => std::fs::write(format!("{}/{frame}.rgba", std::env::var("OUT").unwrap()), &image.bytes).unwrap(),
                }
            }
            next_frame().await;
        }
        if let Some(mut e) = encoder {
            drop(e.stdin.take());
            assert!(e.wait().unwrap().success());
        }
        std::fs::write(std::env::var("EVENTS").unwrap(), log).unwrap();
    }
}
