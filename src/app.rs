//! Screens, input and animations.

use crate::audio::{Audio, TRACKS};
use crate::draw::{alpha, Painter, View, MIN_H, THEMES, W};
use crate::game::{Game, Move, Piece, Rng, N};
use crate::i18n::{Text, LANGS};
use crate::platform;
use crate::record::Recorder;
use crate::settings::{self, Settings};
use crate::splash;
use crate::update::{self, State, Updater};
use macroquad::prelude::*;

const NAME: &str = "KUBIKO";

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Home,
    Play,
}

#[derive(Clone, Copy, PartialEq)]
enum Modal {
    None,
    Settings,
    Language,
    /// What this version brought.
    News,
    /// A newer version is out.
    Update,
}

#[derive(Clone, Copy, PartialEq)]
enum Slider {
    Music,
    Sounds,
}

struct Drag {
    slot: usize,
    /// 0 → 1 as the piece grows out of the tray.
    lift: f32,
}

/// A tray piece flying back after a refused drop.
struct Return {
    slot: usize,
    from: Vec2,
    t: f32,
}

struct Pop {
    cell: (usize, usize),
    t: f32,
}

struct Burst {
    cell: (usize, usize),
    color: u8,
    t: f32,
}

/// An expanding circle, for combos.
struct Ring {
    pos: Vec2,
    color: Color,
    t: f32,
}

/// How spectacular a combo is: 0 (none) to 4.
fn tier(combo: u32) -> usize {
    match combo {
        0 | 1 => 0,
        2..=3 => 1,
        4..=6 => 2,
        7..=11 => 3,
        _ => 4,
    }
}

struct Particle {
    pos: Vec2,
    vel: Vec2,
    color: Color,
    life: f32,
    size: f32,
    spin: f32,
}

struct Floater {
    text: String,
    pos: Vec2,
    size: f32,
    color: Color,
    t: f32,
}

#[derive(Clone, Copy)]
struct Layout {
    cell: f32,
    board: Rect,
    tray_y: f32,
    slot_w: f32,
}

impl Layout {
    fn new(h: f32) -> Layout {
        let cell = 46.0;
        let side = cell * N as f32;
        let spare = (h - MIN_H).max(0.0);
        let board = Rect::new((W - side) / 2.0, 144.0 + spare * 0.4, side, side);
        Layout { cell, board, tray_y: board.y + side + 92.0 + spare * 0.2, slot_w: W / 3.0 }
    }

    fn cell_center(&self, x: usize, y: usize) -> Vec2 {
        vec2(
            self.board.x + (x as f32 + 0.5) * self.cell,
            self.board.y + (y as f32 + 0.5) * self.cell,
        )
    }

    fn slot_center(&self, slot: usize) -> Vec2 {
        vec2((slot as f32 + 0.5) * self.slot_w, self.tray_y)
    }
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Overshoots a little before settling.
fn ease_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * t * t * t + 1.7 * t * t
}

pub struct App {
    painter: Painter,
    audio: Audio,
    settings: Settings,
    game: Game,
    in_progress: bool,
    best: u32,
    screen: Screen,
    modal: Modal,
    age: f32,
    screen_age: f32,
    /// Seconds into the start animation; `None` once it is over.
    splash: Option<f32>,
    modal_age: f32,
    deal_age: f32,
    shown_score: f32,
    drag: Option<Drag>,
    slider: Option<Slider>,
    /// Language list: scroll offset and, while a finger is down, where it started.
    scroll: f32,
    swipe: Option<(Vec2, f32, bool)>,
    returning: Option<Return>,
    pops: Vec<Pop>,
    bursts: Vec<Burst>,
    particles: Vec<Particle>,
    floaters: Vec<Floater>,
    rings: Vec<Ring>,
    /// Brightness of the whole-screen flash and its color.
    flash: (f32, Color),
    shake: f32,
    fx: Rng,
    quit: bool,
    recorder: Recorder,
    updater: Updater,
    /// The offer to update has been answered with "later".
    postponed: bool,
    /// This version runs for the first time after an older one.
    updated: bool,
}

impl App {
    pub async fn new() -> App {
        let seed = (macroquad::miniquad::date::now() * 1000.0) as u64;
        let stored = platform::load();
        let mut save = settings::parse(&stored, &platform::locale());
        let updated = !stored.is_empty() && save.seen != update::VERSION;
        let in_progress = save.game.is_some();
        // A different tune greets the player at every start.
        save.settings.track = (save.settings.track + 1) % TRACKS;
        let mut app = App {
            painter: Painter::new(),
            audio: Audio::new(save.settings.music, save.settings.track).await,
            game: save.game.unwrap_or_else(|| Game::new(seed)),
            settings: save.settings,
            in_progress,
            best: save.best,
            screen: Screen::Home,
            modal: Modal::None,
            age: 0.0,
            screen_age: 0.0,
            splash: Some(0.0),
            modal_age: 0.0,
            deal_age: 0.0,
            shown_score: 0.0,
            drag: None,
            slider: None,
            scroll: 0.0,
            swipe: None,
            returning: None,
            pops: Vec::new(),
            bursts: Vec::new(),
            particles: Vec::new(),
            floaters: Vec::new(),
            rings: Vec::new(),
            flash: (0.0, WHITE),
            shake: 0.0,
            fx: Rng(seed ^ 0x5EED),
            quit: false,
            recorder: Recorder::new(),
            updater: Updater::new(),
            postponed: false,
            updated,
        };
        if app.settings.updates {
            app.updater.check();
        }
        if cfg!(any(target_os = "android", target_arch = "wasm32")) {
            platform::set_icon(app.settings.theme);
        }
        app.recorder.log("open", env!("CARGO_PKG_VERSION"), &app.game);
        app.save();
        app
    }

    pub async fn update_audio(&mut self) {
        self.audio.update(get_frame_time().min(0.05)).await;
        if self.settings.track != self.audio.track() {
            self.settings.track = self.audio.track();
            self.save();
        }
    }

    pub fn should_quit(&self) -> bool {
        self.quit
    }

    fn text(&self) -> &'static Text {
        &LANGS[self.settings.lang]
    }

    fn save(&self) {
        let game = self.in_progress.then_some(&self.game);
        platform::store(&settings::serialize(&self.settings, self.best, game));
    }

    fn buzz(&self, ms: u32) {
        if self.settings.vibration {
            platform::vibrate(ms);
        }
    }

    fn goto(&mut self, screen: Screen) {
        self.screen = screen;
        self.screen_age = 0.0;
        self.modal = Modal::None;
        self.drag = None;
        self.save();
    }

    fn open(&mut self, modal: Modal) {
        self.modal = modal;
        self.modal_age = 0.0;
        self.drag = None;
        self.slider = None;
    }

    fn clear_effects(&mut self) {
        self.pops.clear();
        self.bursts.clear();
        self.particles.clear();
        self.floaters.clear();
        self.rings.clear();
        self.flash.0 = 0.0;
        self.returning = None;
        self.shake = 0.0;
    }

    fn start(&mut self, fresh: bool) {
        if fresh {
            let seed = self.game.rng.next();
            self.game = Game::new(seed);
        }
        self.in_progress = true;
        self.recorder.log(if fresh { "new" } else { "resume" }, "", &self.game);
        self.shown_score = self.game.score as f32;
        self.deal_age = 0.0;
        self.clear_effects();
        self.goto(Screen::Play);
    }

    fn back(&mut self) {
        match (self.screen, self.modal) {
            (_, Modal::Settings) => {
                self.modal = Modal::None;
                self.save();
            }
            (_, Modal::Language | Modal::News) => self.open(Modal::Settings),
            (_, Modal::Update) => self.postpone(),
            (Screen::Play, _) => self.goto(Screen::Home),
            (Screen::Home, _) => {
                if cfg!(any(target_os = "android", target_arch = "wasm32")) {
                    platform::to_background();
                } else {
                    self.quit = true;
                }
            }
        }
    }

    // ---------------------------------------------------------------- frame

    pub fn frame(&mut self) {
        // Long stalls (app in background) must not teleport animations.
        let dt = get_frame_time().min(0.05);
        if get_frame_time() > 0.05 && self.age > 1.0 {
            let ms = format!("{:.0}", get_frame_time() * 1000.0);
            self.recorder.log("slow", &ms, &self.game);
        }
        self.painter.view = View::current();
        self.painter.theme = &THEMES[self.settings.theme];
        self.age += dt;
        self.screen_age += dt;
        self.modal_age += dt;
        self.deal_age += dt;

        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Back) {
            self.back();
        }
        // Sent by the Android activity when it leaves and returns to the screen.
        if is_key_pressed(KeyCode::F11) {
            self.audio.set_muted(true);
            self.save();
        }
        if is_key_pressed(KeyCode::F12) {
            self.audio.set_muted(false);
        }

        let p = self.painter.view.pointer();
        let pressed = is_mouse_button_pressed(MouseButton::Left);
        // A modal or a screen change swallows the press that caused it.
        let mut tap = pressed.then_some(p);

        self.updater.poll(dt);
        if self.updater.restart {
            self.save();
            self.quit = true;
        }

        self.painter.background();
        if let Some(t) = self.splash {
            let t = t + dt;
            splash::draw(&self.painter, t);
            self.splash = (t < splash::LENGTH && tap.is_none()).then_some(t);
            self.screen_age = 0.0;
            return;
        }
        // News wait for the home screen: a game is never interrupted.
        if self.screen == Screen::Home && self.modal == Modal::None && self.screen_age > 0.5 {
            if self.updated {
                self.updated = false;
                self.open(Modal::News);
            } else if self.updater.state == State::Available && !self.postponed {
                self.open(Modal::Update);
            }
        }
        match self.screen {
            Screen::Home => {
                let mut t = if self.modal == Modal::None { tap.take() } else { None };
                self.home_screen(&mut t);
            }
            Screen::Play => {
                if self.modal == Modal::None {
                    self.play_input(p, pressed, &mut tap);
                    tap = None;
                }
                self.update_effects(dt);
                self.play_screen(p);
            }
        }
        match self.modal {
            Modal::None => {}
            Modal::Settings => self.settings_modal(tap, p),
            Modal::Language => self.language_modal(p),
            Modal::News => self.news_modal(tap),
            Modal::Update => self.update_modal(tap),
        }
    }

    // ---------------------------------------------------------------- widgets

    /// A pill button that pops in `delay` seconds after `age`; true when tapped.
    fn button(&self, r: Rect, label: &str, color: Color, age: f32, tap: &mut Option<Vec2>) -> bool {
        let k = ease_back((age / 0.32).max(0.0));
        if k <= 0.01 {
            return false;
        }
        let hit = tap.is_some_and(|p| r.contains(p));
        let held = is_mouse_button_down(MouseButton::Left) && r.contains(self.painter.view.pointer());
        let k = k * if held { 0.96 } else { 1.0 };
        let c = r.center();
        let s = Rect::new(c.x - r.w * k / 2.0, c.y - r.h * k / 2.0, r.w * k, r.h * k);
        let shade = Color::new(color.r * 0.65, color.g * 0.65, color.b * 0.65, 1.0);
        self.painter.rrect(Rect::new(s.x, s.y + 4.0, s.w, s.h), s.h * 0.4, shade);
        self.painter.rrect(s, s.h * 0.4, color);
        let th = self.painter.theme;
        let ink = if color == th.accent || color == th.gold { th.on_accent } else { th.text };
        self.painter.text(label, c.x, c.y, r.h * 0.4, ink, k, r.w - 20.0);
        if hit {
            *tap = None;
            self.audio.click(self.settings.sounds);
            self.buzz(10);
        }
        hit
    }

    fn gear(&self, c: Vec2, tap: &mut Option<Vec2>) -> bool {
        let r = Rect::new(c.x - 24.0, c.y - 24.0, 48.0, 48.0);
        self.painter.rrect(r, 16.0, self.painter.theme.panel);
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            let d = vec2(a.cos(), a.sin());
            self.painter.line(c + d * 7.0, c + d * 14.0, 5.5, self.painter.theme.text);
        }
        self.painter.circle(c.x, c.y, 10.0, self.painter.theme.text);
        self.painter.circle(c.x, c.y, 4.5, self.painter.theme.panel);
        tap.is_some_and(|p| r.contains(p)) && {
            *tap = None;
            self.audio.click(self.settings.sounds);
            true
        }
    }

    fn logo(&self, y: f32) {
        let letters: Vec<char> = NAME.chars().collect();
        let step = 54.0;
        let x0 = W / 2.0 - step * (letters.len() as f32 - 1.0) / 2.0;
        for (i, ch) in letters.iter().enumerate() {
            let k = ease_back((self.screen_age - i as f32 * 0.06) / 0.4);
            let bob = (self.age * 2.2 + i as f32 * 0.7).sin() * 3.0;
            let x = x0 + i as f32 * step;
            let y = y + bob - (1.0 - k) * 40.0;
            self.painter.tile(x, y, 52.0 * k, self.painter.theme.blocks[i % 6], 0.0);
            self.painter.text(&ch.to_string(), x, y - 2.0, 32.0, WHITE, k, 50.0);
        }
    }

    // ---------------------------------------------------------------- screens

    fn home_screen(&mut self, tap: &mut Option<Vec2>) {
        let h = self.painter.view.h;
        let t = self.text();
        // Slowly drifting blocks behind the menu.
        for i in 0..14 {
            let fi = i as f32;
            let y = (fi * 137.0 + self.age * (14.0 + fi % 4.0 * 6.0)) % (h + 80.0) - 40.0;
            let x = (fi * 83.0 + 30.0) % W;
            let c = alpha(self.painter.theme.blocks[i % 6], 0.12);
            self.painter.tile(x, y, 24.0 + fi % 3.0 * 12.0, c, self.age * 0.2 + fi);
        }
        self.logo(h * 0.24);
        self.painter.text(t.tagline, W / 2.0, h * 0.24 + 62.0, 18.0, self.painter.theme.muted, 1.0, 360.0);
        if self.best > 0 {
            let line = format!("{}: {}", t.best, self.best);
            self.painter.text(&line, W / 2.0, h * 0.43, 24.0, self.painter.theme.gold, 1.0, 340.0);
        }
        let mut y = h * 0.52;
        let age = self.screen_age;
        if self.in_progress {
            if self.button(Rect::new(80.0, y, 240.0, 64.0), t.resume, self.painter.theme.accent, age - 0.15, tap) {
                self.start(false);
                return;
            }
            y += 82.0;
        }
        let (label, color) = if self.in_progress { (t.new_game, self.painter.theme.panel) } else { (t.play, self.painter.theme.accent) };
        if self.button(Rect::new(80.0, y, 240.0, 64.0), label, color, age - 0.22, tap) {
            self.start(true);
            return;
        }
        if self.button(Rect::new(80.0, y + 82.0, 240.0, 56.0), t.settings, self.painter.theme.panel, age - 0.29, tap) {
            self.open(Modal::Settings);
        }
    }

    // ---------------------------------------------------------------- playing

    /// Where the dragged piece floats and the board cell it would snap to.
    fn drag_target(&self, piece: Piece, p: Vec2, l: &Layout) -> (Vec2, Option<(usize, usize)>) {
        let (w, h) = piece.size();
        // Hover above the finger so it never hides the piece.
        let center = vec2(p.x, p.y - 40.0 - h as f32 * l.cell / 2.0);
        let gx = (center.x - w as f32 * l.cell / 2.0 - l.board.x) / l.cell;
        let gy = (center.y - h as f32 * l.cell / 2.0 - l.board.y) / l.cell;
        let cell = self.game.snap(piece, gx, gy);
        (center, cell)
    }

    fn play_input(&mut self, p: Vec2, pressed: bool, tap: &mut Option<Vec2>) {
        let l = Layout::new(self.painter.view.h);
        if self.gear(vec2(W - 40.0, 44.0), tap) {
            self.open(Modal::Settings);
            return;
        }
        let home = Rect::new(16.0, 20.0, 48.0, 48.0);
        if tap.is_some_and(|t| home.contains(t)) {
            self.audio.click(self.settings.sounds);
            self.goto(Screen::Home);
            return;
        }
        if pressed {
            for slot in 0..3 {
                let area = Rect::new(slot as f32 * l.slot_w, l.tray_y - 75.0, l.slot_w, 160.0);
                if area.contains(p) && self.game.tray[slot].is_some() {
                    self.drag = Some(Drag { slot, lift: 0.0 });
                    self.returning = None;
                    self.audio.pick(self.settings.sounds);
                    self.buzz(8);
                }
            }
        }
        if self.drag.is_some() && !is_mouse_button_down(MouseButton::Left) {
            let Some(drag) = self.drag.take() else { return };
            let Some(piece) = self.game.tray[drag.slot] else { return };
            let (center, cell) = self.drag_target(piece, p, &l);
            self.drop_piece(drag.slot, cell, center, &l);
        }
    }

    fn drop_piece(&mut self, slot: usize, cell: Option<(usize, usize)>, from: Vec2, l: &Layout) {
        match cell {
            Some((x, y)) => self.recorder.log("move", &format!("{slot},{x},{y}"), &self.game),
            None => {
                // Where it was let go, in cells from the board's corner.
                let at = (from - vec2(l.board.x, l.board.y)) / l.cell;
                self.recorder.log("miss", &format!("{slot},{:.1},{:.1}", at.x, at.y), &self.game);
            }
        }
        match cell.and_then(|(x, y)| self.game.place(slot, x, y)) {
            Some(mv) => self.on_move(mv, l),
            None => self.returning = Some(Return { slot, from, t: 0.0 }),
        }
    }

    fn on_move(&mut self, mv: Move, l: &Layout) {
        let v = self.settings.sounds;
        for &cell in &mv.placed {
            self.pops.push(Pop { cell, t: 0.0 });
        }
        let origin = mv.placed[0];
        let at = mv
            .placed
            .iter()
            .fold(Vec2::ZERO, |a, &(x, y)| a + l.cell_center(x, y))
            / mv.placed.len() as f32;
        self.floaters.push(Floater {
            text: format!("+{}", mv.gained),
            pos: at,
            size: 24.0,
            color: self.painter.theme.text,
            t: 0.0,
        });
        if mv.lines == 0 {
            self.audio.place(v);
            self.buzz(15);
        } else {
            self.audio.clear(mv.combo, v);
            self.buzz(30 + 20 * mv.lines);
            self.shake = 3.0 + 2.5 * mv.lines as f32;
            for &(x, y, color) in &mv.cleared {
                // The clearing wave spreads from where the piece landed.
                let d = x.abs_diff(origin.0) + y.abs_diff(origin.1);
                self.bursts.push(Burst { cell: (x, y), color, t: -(d as f32) * 0.025 });
            }
            let mid = vec2(W / 2.0, l.board.y + l.board.h / 2.0);
            let t = self.text();
            // Three or more lines at once are a show of their own.
            let massive = mv.lines >= 3;
            if mv.combo > 1 || massive {
                let level = tier(mv.combo).max(if massive { mv.lines as usize } else { 0 }).min(4);
                let color = self.tier_color(level);
                self.floaters.push(Floater {
                    text: if mv.combo > 1 {
                        format!("{} x{}", t.combo, mv.combo)
                    } else {
                        format!("x{}", mv.lines)
                    },
                    pos: mid,
                    size: 38.0 + 6.0 * level as f32,
                    color,
                    t: 0.0,
                });
                // Each level adds something on top of the ones below.
                for i in 0..level {
                    self.rings.push(Ring { pos: mid, color, t: -0.09 * i as f32 });
                }
                if level >= 2 {
                    self.flash = (0.12 + 0.04 * level as f32, color);
                }
                if level >= 3 {
                    self.confetti(30 * (level - 2));
                }
                self.shake = (self.shake + 1.5 * level as f32).min(14.0);
            }
            if mv.perfect {
                self.floaters.push(Floater {
                    text: t.perfect.into(),
                    pos: mid - vec2(0.0, 56.0),
                    size: 46.0,
                    color: self.painter.theme.accent,
                    t: -0.15,
                });
            }
        }
        if mv.dealt {
            self.deal_age = 0.0;
        }
        self.best = self.best.max(self.game.score);
        self.save();
    }

    fn tier_color(&self, level: usize) -> Color {
        let th = self.painter.theme;
        match level {
            0 | 1 => th.gold,
            2 => th.accent,
            3 => th.blocks[5],
            // The top level cycles through every block color.
            _ => th.blocks[(self.age * 8.0) as usize % 6],
        }
    }

    fn confetti(&mut self, count: usize) {
        for _ in 0..count {
            if self.particles.len() >= 600 {
                break;
            }
            let x = self.fx.below(W as u32) as f32;
            let color = self.painter.theme.blocks[self.fx.below(6) as usize];
            self.particles.push(Particle {
                pos: vec2(x, -(self.fx.below(200) as f32)),
                vel: vec2(self.fx.below(80) as f32 - 40.0, 40.0 + self.fx.below(160) as f32),
                color,
                life: 1.4 + self.fx.below(60) as f32 / 100.0,
                size: 7.0 + self.fx.below(7) as f32,
                spin: x,
            });
        }
    }

    fn update_effects(&mut self, dt: f32) {
        let l = Layout::new(self.painter.view.h);
        for p in &mut self.pops {
            p.t += dt;
        }
        self.pops.retain(|p| p.t < 0.25);

        let mut born = Vec::new();
        for b in &mut self.bursts {
            let before = b.t;
            b.t += dt;
            if before < 0.0 && b.t >= 0.0 {
                born.push((b.cell, b.color));
            }
        }
        self.bursts.retain(|b| b.t < 0.28);
        for ((x, y), color) in born {
            for _ in 0..3 + tier(self.game.combo) {
                if self.particles.len() >= 600 {
                    break;
                }
                let a = self.fx.below(628) as f32 / 100.0;
                let speed = 60.0 + self.fx.below(190) as f32;
                self.particles.push(Particle {
                    pos: l.cell_center(x, y),
                    vel: vec2(a.cos(), a.sin()) * speed - vec2(0.0, 90.0),
                    color: self.painter.theme.blocks[color as usize - 1],
                    life: 0.45 + self.fx.below(35) as f32 / 100.0,
                    size: 7.0 + self.fx.below(9) as f32,
                    spin: a,
                });
            }
        }
        for p in &mut self.particles {
            p.life -= dt;
            p.vel.y += 620.0 * dt;
            p.pos += p.vel * dt;
            p.spin += dt * 7.0;
        }
        self.particles.retain(|p| p.life > 0.0);
        for f in &mut self.floaters {
            f.t += dt;
        }
        self.floaters.retain(|f| f.t < 1.1);
        for r in &mut self.rings {
            r.t += dt;
        }
        self.rings.retain(|r| r.t < 0.55);
        self.flash.0 *= (-7.0 * dt).exp();
        if let Some(r) = &mut self.returning {
            r.t += dt / 0.18;
            if r.t >= 1.0 {
                self.returning = None;
            }
        }
        if let Some(d) = &mut self.drag {
            d.lift = (d.lift + dt / 0.1).min(1.0);
        }
        self.shake *= (-9.0 * dt).exp();
        let target = self.game.score as f32;
        self.shown_score += (target - self.shown_score) * (1.0 - (-10.0 * dt).exp());
        if (target - self.shown_score).abs() < 0.6 {
            self.shown_score = target;
        }
    }

    fn piece(&self, piece: Piece, center: Vec2, cell: f32, color: Color) {
        let (w, h) = piece.size();
        let origin = center - vec2(w as f32, h as f32) * cell / 2.0;
        for &(x, y) in piece.cells() {
            self.painter.tile(
                origin.x + (x as f32 + 0.5) * cell,
                origin.y + (y as f32 + 0.5) * cell,
                cell * 0.96,
                color,
                0.0,
            );
        }
    }

    fn play_screen(&mut self, p: Vec2) {
        let h = self.painter.view.h;
        let t = self.text();
        let mut l = Layout::new(h);
        let pa = &self.painter;

        // Header.
        let home = Rect::new(16.0, 20.0, 48.0, 48.0);
        pa.rrect(home, 16.0, self.painter.theme.panel);
        pa.triangle(vec2(28.0, 43.0), vec2(40.0, 32.0), vec2(52.0, 43.0), self.painter.theme.text);
        pa.rrect(Rect::new(32.0, 42.0, 16.0, 14.0), 2.0, self.painter.theme.text);
        // The tap on the gear is handled with the rest of the input.
        self.gear(vec2(W - 40.0, 44.0), &mut None);
        pa.text(t.score, W / 2.0, 26.0, 15.0, self.painter.theme.muted, 1.0, 180.0);
        let pulse = 1.0 + ((self.game.score as f32 - self.shown_score) / 200.0).min(0.2);
        pa.text(&format!("{:.0}", self.shown_score), W / 2.0, 62.0, 42.0, self.painter.theme.text, pulse, 220.0);
        pa.text(&format!("{}: {}", t.best, self.best), W / 2.0, 100.0, 16.0, self.painter.theme.gold, 1.0, 240.0);
        // Board.
        if self.shake > 0.3 {
            l.board.x += (self.age * 71.0).sin() * self.shake;
            l.board.y += (self.age * 57.0).cos() * self.shake;
        }
        let b = l.board;
        let level = tier(self.game.combo);
        if level > 0 {
            let color = self.tier_color(level);
            let pulse = 0.75 + 0.25 * (self.age * (3.0 + level as f32 * 2.0)).sin();
            for i in 1..=level {
                let d = 10.0 + 4.0 * i as f32;
                let r = Rect::new(b.x - d, b.y - d, b.w + 2.0 * d, b.h + 2.0 * d);
                pa.rrect(r, 14.0 + d, alpha(color, 0.16 * pulse));
            }
        }
        pa.rrect(Rect::new(b.x - 10.0, b.y - 10.0, b.w + 20.0, b.h + 20.0), 18.0, self.painter.theme.panel);
        pa.rrect(Rect::new(b.x - 4.0, b.y - 4.0, b.w + 8.0, b.h + 8.0), 12.0, self.painter.theme.well);

        let dragged = self
            .drag
            .as_ref()
            .and_then(|d| self.game.tray[d.slot].map(|piece| (d.slot, d.lift, piece)));
        let target = dragged.and_then(|(_, _, piece)| {
            let (_, cell) = self.drag_target(piece, p, &l);
            cell.map(|(x, y)| (piece, x, y))
        });
        let (rows, cols) = target.map_or((0, 0), |(piece, x, y)| self.game.preview(piece, x, y));

        for y in 0..N {
            for x in 0..N {
                let c = l.cell_center(x, y);
                let s = l.cell - 4.0;
                pa.rrect(Rect::new(c.x - s / 2.0, c.y - s / 2.0, s, s), 9.0, self.painter.theme.cell);
                let color = self.game.board[y][x];
                if color == 0 {
                    continue;
                }
                let mut tint = self.painter.theme.blocks[color as usize - 1];
                let mut size = l.cell * 0.96;
                // Lines about to be completed light up in the dragged color.
                if rows & (1 << y) != 0 || cols & (1 << x) != 0 {
                    if let Some((piece, _, _)) = target {
                        tint = self.painter.theme.blocks[piece.color as usize - 1];
                        size *= 1.0 + 0.04 * (self.age * 14.0).sin();
                    }
                }
                if let Some(pop) = self.pops.iter().find(|pp| pp.cell == (x, y)) {
                    size *= 0.7 + 0.3 * ease_back(pop.t / 0.25);
                }
                pa.tile(c.x, c.y, size, tint, 0.0);
            }
        }
        // Ghost of the drop position.
        if let Some((piece, x, y)) = target {
            for &(dx, dy) in piece.cells() {
                let c = l.cell_center(x + dx as usize, y + dy as usize);
                pa.tile(c.x, c.y, l.cell * 0.96, alpha(self.painter.theme.blocks[piece.color as usize - 1], 0.4), 0.0);
            }
        }
        for burst in &self.bursts {
            let c = l.cell_center(burst.cell.0, burst.cell.1);
            let color = self.painter.theme.blocks[burst.color as usize - 1];
            let k = (burst.t / 0.28).clamp(0.0, 1.0);
            // Swell, flash white, vanish.
            let size = l.cell * (1.0 + 0.25 * (k * 3.14).sin()) * (1.0 - k * k);
            let flash = Color::new(
                color.r + (1.0 - color.r) * k,
                color.g + (1.0 - color.g) * k,
                color.b + (1.0 - color.b) * k,
                1.0 - k * 0.5,
            );
            pa.tile(c.x, c.y, size, flash, k * 0.8);
        }

        // Tray.
        for slot in 0..3 {
            let Some(piece) = self.game.tray[slot] else { continue };
            if dragged.is_some_and(|d| d.0 == slot) {
                continue;
            }
            let (pw, ph) = piece.size();
            let small = (l.slot_w * 0.9 / pw.max(ph) as f32).min(24.0);
            let k = ease_back((self.deal_age - slot as f32 * 0.07) / 0.3);
            let mut center = l.slot_center(slot);
            let mut size = small * k;
            if let Some(r) = self.returning.as_ref().filter(|r| r.slot == slot) {
                let e = ease_out(r.t);
                center = r.from.lerp(center, e);
                size = l.cell + (small - l.cell) * e;
            }
            let fits = crate::game::fits_anywhere(self.game.mask(), piece.shape);
            let color = alpha(self.painter.theme.blocks[piece.color as usize - 1], if fits { 1.0 } else { 0.35 });
            self.piece(piece, center, size, color);
        }
        if self.game.score == 0 && self.drag.is_none() {
            let a = 0.6 + 0.4 * (self.age * 3.0).sin();
            pa.text(t.hint, W / 2.0, l.tray_y + 92.0, 15.0, alpha(self.painter.theme.muted, a), 1.0, 370.0);
        }

        for part in &self.particles {
            let fade = (part.life * 3.0).min(1.0);
            pa.tile(part.pos.x, part.pos.y, part.size * fade, alpha(part.color, fade), part.spin);
        }
        if let Some((slot, lift, piece)) = dragged {
            let (center, _) = self.drag_target(piece, p, &l);
            let (pw, ph) = piece.size();
            let small = (l.slot_w * 0.9 / pw.max(ph) as f32).min(24.0);
            let e = ease_out(lift);
            let pos = l.slot_center(slot).lerp(center, e);
            self.piece(piece, pos, small + (l.cell - small) * e, self.painter.theme.blocks[piece.color as usize - 1]);
        }
        for r in self.rings.iter().filter(|r| r.t >= 0.0) {
            let k = r.t / 0.55;
            let radius = 30.0 + 230.0 * ease_out(k);
            const SEGMENTS: usize = 48;
            let at = |i: usize| {
                let a = i as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
                r.pos + vec2(a.cos(), a.sin()) * radius
            };
            for i in 0..SEGMENTS {
                pa.line(at(i), at(i + 1), 9.0 * (1.0 - k), alpha(r.color, 1.0 - k));
            }
        }
        if self.flash.0 > 0.01 {
            pa.wash(alpha(self.flash.1, self.flash.0));
        }
        for f in &self.floaters {
            if f.t < 0.0 {
                continue;
            }
            let fade = ((1.1 - f.t) * 3.0).clamp(0.0, 1.0);
            let y = f.pos.y - ease_out(f.t / 1.1) * 40.0;
            let zoom = ease_back(f.t / 0.25);
            pa.text(&f.text, f.pos.x, y + 2.0, f.size, alpha(self.painter.theme.bg_top, 0.7 * fade), zoom, 370.0);
            pa.text(&f.text, f.pos.x, y, f.size, alpha(f.color, fade), zoom, 370.0);
        }
    }

    // ---------------------------------------------------------------- modals

    fn settings_modal(&mut self, mut tap: Option<Vec2>, p: Vec2) {
        // The tap that opened the dialog must not press anything inside it.
        if self.modal_age == 0.0 {
            tap = None;
        }
        let h = self.painter.view.h;
        let t = self.text();
        let k = ease_out(self.modal_age / 0.25);
        self.painter.dim(0.75 * k);
        let top = h / 2.0 - 320.0 + (1.0 - k) * 60.0;
        self.painter.rrect(Rect::new(30.0, top, 340.0, 640.0), 26.0, self.painter.theme.panel);
        self.painter.text(t.settings, W / 2.0, top + 38.0, 28.0, self.painter.theme.text, 1.0, 300.0);

        if !is_mouse_button_down(MouseButton::Left) {
            if self.slider.take().is_some() {
                self.audio.click(self.settings.sounds);
                self.save();
            }
        }
        for (i, (which, label)) in [(Slider::Music, t.music), (Slider::Sounds, t.sounds)]
            .into_iter()
            .enumerate()
        {
            let y = top + 92.0 + i as f32 * 82.0;
            let (x0, width) = (70.0, 260.0);
            let value = match which {
                Slider::Music => self.settings.music,
                Slider::Sounds => self.settings.sounds,
            };
            if which == Slider::Music {
                let title = format!("{label} {}/{TRACKS}", self.audio.track() + 1);
                self.painter.text(&title, W / 2.0, y, 18.0, self.painter.theme.muted, 1.0, 190.0);
                // Arrows step through the tunes.
                for (x, step) in [(82.0f32, TRACKS - 1), (318.0, 1)] {
                    let d = if step == 1 { 1.0 } else { -1.0 };
                    self.painter.circle(x, y, 17.0, self.painter.theme.well);
                    self.painter.triangle(
                        vec2(x - 4.0 * d, y - 7.0),
                        vec2(x + 7.0 * d, y),
                        vec2(x - 4.0 * d, y + 7.0),
                        self.painter.theme.text,
                    );
                    if tap.is_some_and(|p| p.distance(vec2(x, y)) < 22.0) {
                        tap = None;
                        self.audio.select(self.audio.track() + step);
                        self.audio.click(self.settings.sounds);
                        self.buzz(10);
                    }
                }
            } else {
                self.painter.text(label, W / 2.0, y, 18.0, self.painter.theme.muted, 1.0, 280.0);
            }
            self.painter.rrect(Rect::new(x0, y + 26.0, width, 10.0), 5.0, self.painter.theme.well);
            self.painter.rrect(Rect::new(x0, y + 26.0, width * value, 10.0), 5.0, self.painter.theme.accent);
            self.painter.circle(x0 + width * value, y + 31.0, 14.0, self.painter.theme.text);
            if tap.is_some_and(|p| Rect::new(x0 - 20.0, y + 10.0, width + 40.0, 44.0).contains(p)) {
                self.slider = Some(which);
            }
            if self.slider == Some(which) {
                let v = ((p.x - x0) / width).clamp(0.0, 1.0);
                match which {
                    Slider::Music => {
                        self.settings.music = v;
                        self.audio.set_music(v);
                    }
                    Slider::Sounds => self.settings.sounds = v,
                }
            }
        }

        let age = self.modal_age;
        let state = if self.settings.vibration { t.on } else { t.off };
        let label = format!("{}: {}", t.vibration, state);
        let th = self.painter.theme;
        let color = if self.settings.vibration { th.accent } else { th.well };
        if self.button(Rect::new(70.0, top + 260.0, 260.0, 52.0), &label, color, age, &mut tap) {
            self.settings.vibration = !self.settings.vibration;
            self.buzz(40);
            self.save();
        }
        let row = Rect::new(70.0, top + 328.0, 260.0, 52.0);
        let label = format!("     {}", t.name);
        let language = self.button(row, &label, self.painter.theme.well, age, &mut tap);
        self.globe(vec2(row.x + 34.0, row.y + row.h / 2.0), self.painter.theme.text);
        if language {
            // Open with the current language in view.
            self.scroll = (self.settings.lang as f32 - 3.0).max(0.0) * 58.0;
            self.swipe = None;
            self.open(Modal::Language);
            return;
        }
        // Theme swatches: each shows its background and accent.
        let th = self.painter.theme;
        self.painter.text(t.theme, W / 2.0, top + 408.0, 18.0, th.muted, 1.0, 280.0);
        for (i, theme) in THEMES.iter().enumerate() {
            let c = vec2(75.0 + i as f32 * 50.0, top + 448.0);
            if i == self.settings.theme {
                self.painter.circle(c.x, c.y, 23.0, th.text);
            }
            self.painter.circle(c.x, c.y, 20.0, theme.muted);
            self.painter.circle(c.x, c.y, 18.5, theme.bg_bottom);
            self.painter.circle(c.x, c.y, 9.0, theme.accent);
            if tap.is_some_and(|p| p.distance(c) < 25.0) {
                tap = None;
                self.settings.theme = i;
                self.painter.theme = theme;
                platform::set_icon(i);
                self.audio.click(self.settings.sounds);
                self.buzz(10);
                self.save();
            }
        }
        let playing = self.screen == Screen::Play;
        if playing
            && self.button(Rect::new(70.0, top + 502.0, 124.0, 56.0), t.new_game, self.painter.theme.well, age, &mut tap)
        {
            self.start(true);
            return;
        }
        let done = if playing {
            Rect::new(206.0, top + 502.0, 124.0, 56.0)
        } else {
            Rect::new(70.0, top + 502.0, 260.0, 56.0)
        };
        if self.button(done, t.done, self.painter.theme.gold, age, &mut tap) {
            self.modal = Modal::None;
            self.save();
            return;
        }
        // The version leads to its news, or to a newer one.
        let row = Rect::new(60.0, top + 580.0, 280.0, 44.0);
        let newer = self.updater.release.as_ref();
        let (label, color) = match newer {
            Some(r) => (format!("{} {}", t.update_out, r.version), th.gold),
            None => (format!("{} {}  ·  {}", t.version, update::VERSION, t.whats_new), th.muted),
        };
        self.painter.text(&label, W / 2.0, row.y + 22.0, 16.0, color, 1.0, 270.0);
        if tap.is_some_and(|p| row.contains(p)) {
            let next = if newer.is_some() { Modal::Update } else { Modal::News };
            self.audio.click(self.settings.sounds);
            self.open(next);
        }
    }

    /// A dialog with a title, a version and notes; `extra` is the room below
    /// them. Returns the top of that room.
    fn notes_panel(&self, title: &str, version: &str, notes: &[String], extra: f32) -> f32 {
        const LINE: f32 = 23.0;
        const MOST: usize = 14;
        let th = self.painter.theme;
        let k = ease_out(self.modal_age / 0.25);
        self.painter.dim(0.75 * k);
        let mut lines: Vec<(bool, String)> = Vec::new();
        for note in notes {
            let wrapped = self.painter.wrap(note, 17.0, 262.0);
            lines.extend(wrapped.into_iter().enumerate().map(|(i, l)| (i == 0, l)));
        }
        lines.truncate(MOST);
        let gaps = lines.iter().filter(|l| l.0).count() as f32 * 8.0;
        let body = lines.len() as f32 * LINE + gaps;
        let height = 112.0 + body + extra;
        let top = (self.painter.view.h - height) / 2.0 + (1.0 - k) * 60.0;
        self.painter.rrect(Rect::new(30.0, top, 340.0, height), 26.0, th.panel);
        self.painter.text(title, W / 2.0, top + 38.0, 26.0, th.text, 1.0, 300.0);
        self.painter.text(version, W / 2.0, top + 72.0, 19.0, th.gold, 1.0, 300.0);
        let mut y = top + 100.0;
        let mut bullet = 0;
        for (first, line) in &lines {
            if *first {
                y += 8.0;
                // Little blocks of the theme for bullets.
                self.painter.tile(59.0, y + 9.0, 13.0, th.blocks[bullet % 6], 0.0);
                bullet += 1;
            }
            self.painter.text_left(line, 74.0, y + 9.0, 17.0, th.text, 270.0);
            y += LINE;
        }
        top + 112.0 + body
    }

    fn news_modal(&mut self, tap: Option<Vec2>) {
        let mut tap = tap.filter(|_| self.modal_age > 0.0);
        let t = self.text();
        let notes = update::in_language(&update::own_notes(), t.code);
        let version = format!("{} {}", t.version, update::VERSION);
        let asks = platform::CAN_UPDATE;
        let y = self.notes_panel(t.whats_new, &version, &notes, if asks { 156.0 } else { 88.0 });
        let (th, age) = (self.painter.theme, self.modal_age);
        if asks {
            let on = self.settings.updates;
            let label = format!("{}: {}", t.look_for_updates, if on { t.on } else { t.off });
            let color = if on { th.accent } else { th.well };
            if self.button(Rect::new(60.0, y + 10.0, 280.0, 50.0), &label, color, age, &mut tap) {
                self.settings.updates = !on;
                self.buzz(10);
                self.save();
                if !on {
                    self.updater.check();
                }
            }
        }
        let done = Rect::new(60.0, y + if asks { 78.0 } else { 10.0 }, 280.0, 54.0);
        if self.button(done, t.done, th.gold, age, &mut tap) {
            self.modal = Modal::None;
        }
    }

    fn postpone(&mut self) {
        self.updater.cancel();
        self.postponed = true;
        self.modal = Modal::None;
    }

    fn update_modal(&mut self, tap: Option<Vec2>) {
        let mut tap = tap.filter(|_| self.modal_age > 0.0);
        let t = self.text();
        let Some(release) = &self.updater.release else {
            self.modal = Modal::None;
            return;
        };
        let notes = update::in_language(&release.notes, t.code);
        let version = format!("{}  >  {}", update::VERSION, release.version);
        let y = self.notes_panel(t.update_out, &version, &notes, 116.0);
        let (th, age) = (self.painter.theme, self.modal_age);
        let state = self.updater.state;
        if matches!(state, State::Loading | State::Installing) {
            self.painter.text(t.loading, W / 2.0, y + 6.0, 16.0, th.muted, 1.0, 280.0);
            self.painter.rrect(Rect::new(60.0, y + 20.0, 280.0, 10.0), 5.0, th.well);
            let done = (280.0 * self.updater.progress()).max(10.0);
            self.painter.rrect(Rect::new(60.0, y + 20.0, done, 10.0), 5.0, th.accent);
        } else if state == State::Failed {
            self.painter.text(t.update_failed, W / 2.0, y + 14.0, 16.0, th.gold, 1.0, 280.0);
        }
        if self.button(Rect::new(60.0, y + 40.0, 124.0, 54.0), t.later, th.well, age, &mut tap) {
            self.postpone();
            return;
        }
        let ready = matches!(state, State::Available | State::Failed);
        let color = if ready { th.gold } else { th.well };
        if self.button(Rect::new(196.0, y + 40.0, 144.0, 54.0), t.update, color, age, &mut tap) && ready {
            self.updater.install();
        }
    }

    /// A scrollable list: drag or use the wheel, tap to choose.
    fn language_modal(&mut self, p: Vec2) {
        const ROW: f32 = 58.0;
        let h = self.painter.view.h;
        let th = self.painter.theme;
        let k = ease_out(self.modal_age / 0.25);
        self.painter.dim(0.75 * k);
        let panel = Rect::new(30.0, 60.0 + (1.0 - k) * 60.0, 340.0, h - 120.0);
        self.painter.rrect(panel, 26.0, th.panel);
        let list = Rect::new(panel.x + 20.0, panel.y + 72.0, panel.w - 40.0, panel.h - 92.0);
        let max = (LANGS.len() as f32 * ROW - list.h).max(0.0);
        let wheel = mouse_wheel().1;
        if wheel != 0.0 {
            self.scroll = (self.scroll - wheel.signum() * ROW).clamp(0.0, max);
        }

        let mut chosen = None;
        let down = is_mouse_button_down(MouseButton::Left);
        if self.modal_age > 0.0 && is_mouse_button_pressed(MouseButton::Left) {
            self.swipe = Some((p, self.scroll, false));
        }
        if let Some((from, start, moved)) = self.swipe {
            let moved = moved || (p.y - from.y).abs() > 8.0;
            if moved {
                self.scroll = (start + from.y - p.y).clamp(0.0, max);
            }
            self.swipe = Some((from, start, moved));
            if !down {
                self.swipe = None;
                if !moved && list.contains(p) {
                    chosen = Some(((p.y - list.y + self.scroll) / ROW) as usize);
                } else if !moved && !panel.contains(p) {
                    self.open(Modal::Settings);
                    return;
                }
            }
        }

        for (i, lang) in LANGS.iter().enumerate() {
            let y = list.y + i as f32 * ROW - self.scroll;
            // Rows fade out at the edges instead of being cut.
            let over = (list.y - y).max(y + ROW - 8.0 - (list.y + list.h)).max(0.0);
            let a = 1.0 - over / 20.0;
            if a <= 0.0 {
                continue;
            }
            let (fill, ink) = if i == self.settings.lang { (th.accent, th.on_accent) } else { (th.well, th.text) };
            self.painter.rrect(Rect::new(list.x, y, list.w, ROW - 8.0), 16.0, alpha(fill, a));
            self.painter.text(lang.name, W / 2.0, y + 25.0, 21.0, alpha(ink, a), 1.0, list.w - 20.0);
        }
        // Title is drawn after the rows so they pass underneath it.
        self.painter.rrect(Rect::new(panel.x, panel.y, panel.w, 66.0), 26.0, th.panel);
        self.painter.text(self.text().language, W / 2.0, panel.y + 38.0, 26.0, th.text, 1.0, 300.0);

        if let Some(i) = chosen.filter(|&i| i < LANGS.len()) {
            self.settings.lang = i;
            self.audio.click(self.settings.sounds);
            self.buzz(10);
            self.save();
            self.open(Modal::Settings);
        }
    }

    /// The icon on the language button.
    fn globe(&self, c: Vec2, color: Color) {
        let ring = |rx: f32| {
            for i in 0..24 {
                let at = |i: i32| {
                    let a = i as f32 / 24.0 * std::f32::consts::TAU;
                    c + vec2(a.cos() * rx, a.sin() * 12.0)
                };
                self.painter.line(at(i), at(i + 1), 1.8, color);
            }
        };
        ring(12.0);
        ring(5.0);
        self.painter.line(c - vec2(12.0, 0.0), c + vec2(12.0, 0.0), 1.8, color);
    }
}
