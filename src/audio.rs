//! Every sound is synthesized at startup, so the game ships no audio files.

use macroquad::audio::{self, PlaySoundParams, Sound};

const RATE: u32 = 44_100;
pub const TRACKS: usize = 5;
const TAU: f32 = std::f32::consts::TAU;

fn wav(samples: &[f32]) -> Vec<u8> {
    let data = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + data as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    for &s in samples {
        out.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32_000.0) as i16).to_le_bytes());
    }
    out
}

/// A warm, almost pure tone.
#[derive(Clone, Copy)]
struct Note {
    start: f32,
    freq: f32,
    len: f32,
    gain: f32,
    attack: f32,
}

impl Note {
    fn count(&self) -> usize {
        (self.len * RATE as f32) as usize
    }

    /// Adds some of its samples to a tune. Those past the end wrap around, so
    /// loops are seamless.
    fn add(&self, buf: &mut [f32], samples: std::ops::Range<usize>) {
        let first = (self.start * RATE as f32) as usize;
        for i in samples {
            let t = i as f32 / RATE as f32;
            // Smooth rise and fall: no clicks and nothing that sounds struck.
            let rise = 0.5 - 0.5 * (std::f32::consts::PI * (t / self.attack).min(1.0)).cos();
            let env = rise * (1.0 - t / self.len).powi(2);
            let phase = TAU * self.freq * t;
            let v = phase.sin() + 0.08 * (2.0 * phase).sin();
            let j = (first + i) % buf.len();
            buf[j] += v * env * self.gain;
        }
    }
}

fn freq(midi: i32) -> f32 {
    440.0 * 2f32.powf((midi - 69) as f32 / 12.0)
}

fn jingle(notes: &[i32], step: f32, len: f32, gain: f32) -> Vec<u8> {
    tone(notes, step, len, gain, 0.018)
}

/// Notes `step` seconds apart; a longer `attack` makes a softer onset.
fn tone(notes: &[i32], step: f32, len: f32, gain: f32, attack: f32) -> Vec<u8> {
    let total = step * notes.len() as f32 + len;
    let mut buf = vec![0.0; (total * RATE as f32) as usize];
    for (i, &n) in notes.iter().enumerate() {
        let note = Note { start: i as f32 * step, freq: freq(n), len, gain, attack };
        note.add(&mut buf, 0..note.count());
    }
    wav(&buf)
}

struct Track {
    /// Seconds per chord.
    bar: f32,
    chords: [[i32; 4]; 8],
    /// (chord, seconds after it starts, note)
    melody: &'static [(u8, f32, i32)],
    pad_attack: f32,
    note_len: f32,
    note_attack: f32,
}

const LIBRARY: [Track; TRACKS] = [
    // Evening: C major, long pads.
    Track {
        bar: 6.0,
        chords: [[48, 55, 59, 64], [45, 52, 55, 60], [41, 48, 52, 57], [43, 50, 57, 59],
                 [40, 47, 50, 55], [45, 52, 55, 60], [38, 45, 48, 53], [43, 50, 55, 60]],
        melody: &[(0, 1.5, 76), (0, 3.5, 79), (1, 2.0, 72), (2, 1.0, 69), (2, 4.0, 72),
                  (3, 2.5, 74), (4, 1.5, 71), (4, 4.0, 67), (5, 2.0, 69), (5, 4.5, 72),
                  (6, 1.5, 74), (6, 3.5, 69), (7, 1.0, 67), (7, 3.5, 74)],
        pad_attack: 2.5,
        note_len: 2.8,
        note_attack: 0.12,
    },
    // Rain: A minor, sparse drops.
    Track {
        bar: 5.0,
        chords: [[45, 52, 57, 60], [41, 48, 53, 57], [48, 52, 55, 60], [43, 50, 55, 59],
                 [45, 52, 57, 60], [38, 45, 50, 53], [40, 47, 52, 55], [45, 52, 57, 60]],
        melody: &[(0, 0.5, 81), (0, 1.7, 76), (0, 3.4, 72), (1, 1.0, 77), (1, 2.8, 72),
                  (2, 0.6, 79), (2, 2.0, 76), (3, 1.5, 74), (3, 3.2, 71), (4, 0.8, 72),
                  (4, 2.4, 76), (5, 1.2, 74), (5, 3.0, 69), (6, 0.9, 71), (6, 2.6, 67),
                  (7, 1.4, 69)],
        pad_attack: 2.0,
        note_len: 1.8,
        note_attack: 0.05,
    },
    // Sea: D major, a melody that rises and falls like waves.
    Track {
        bar: 7.0,
        chords: [[50, 57, 61, 66], [43, 50, 54, 59], [47, 54, 57, 62], [45, 52, 57, 61],
                 [50, 57, 61, 66], [40, 47, 55, 59], [43, 50, 54, 59], [45, 52, 57, 62]],
        melody: &[(0, 1.0, 66), (0, 2.5, 69), (0, 4.0, 74), (1, 2.0, 71), (2, 1.0, 66),
                  (2, 2.5, 71), (2, 4.0, 74), (3, 2.0, 73), (4, 1.0, 74), (4, 2.5, 78),
                  (5, 2.0, 76), (6, 1.0, 74), (6, 3.0, 71), (7, 2.0, 69)],
        pad_attack: 3.5,
        note_len: 3.5,
        note_attack: 0.4,
    },
    // Forest: G major, soft and a little brighter.
    Track {
        bar: 5.5,
        chords: [[43, 50, 55, 59], [40, 47, 52, 55], [48, 52, 55, 59], [38, 45, 50, 54],
                 [43, 50, 55, 59], [47, 50, 54, 59], [48, 52, 55, 62], [38, 45, 52, 57]],
        melody: &[(0, 1.0, 71), (0, 2.4, 74), (0, 3.8, 79), (1, 2.0, 76), (2, 0.8, 72),
                  (2, 3.0, 76), (3, 1.5, 74), (3, 3.6, 69), (4, 1.0, 67), (4, 3.0, 71),
                  (5, 2.2, 74), (6, 1.0, 76), (6, 2.6, 72), (7, 2.0, 69)],
        pad_attack: 2.2,
        note_len: 2.4,
        note_attack: 0.08,
    },
    // Night: F lydian, almost only pads.
    Track {
        bar: 8.0,
        chords: [[41, 48, 52, 57], [43, 50, 55, 59], [40, 47, 50, 55], [45, 52, 55, 60],
                 [41, 48, 52, 57], [38, 45, 48, 53], [43, 50, 53, 57], [48, 52, 55, 59]],
        melody: &[(0, 3.0, 76), (1, 4.0, 74), (2, 3.5, 71), (3, 4.5, 72), (4, 2.0, 69),
                  (4, 5.0, 72), (5, 3.0, 74), (6, 4.0, 69), (7, 3.0, 67)],
        pad_attack: 4.0,
        note_len: 4.5,
        note_attack: 0.8,
    },
];

/// Writes a tune, all at once or a little at a time.
struct Composer {
    buf: Vec<f32>,
    notes: Vec<Note>,
    /// Samples of the last note that are ready.
    ready: usize,
}

impl Composer {
    fn new(track: usize) -> Self {
        let t = &LIBRARY[track % TRACKS];
        let mut notes = Vec::new();
        let mut note = |start, freq, len, gain, attack| notes.push(Note { start, freq, len, gain, attack });
        for (i, chord) in t.chords.iter().enumerate() {
            let start = i as f32 * t.bar;
            for &n in chord {
                // Two slightly detuned voices give a slow shimmer.
                note(start, freq(n), t.bar * 1.6, 0.045, t.pad_attack);
                note(start, freq(n) * 1.003, t.bar * 1.6, 0.03, t.pad_attack * 1.2);
            }
        }
        for &(bar, at, n) in t.melody {
            let start = bar as f32 * t.bar + at;
            for (echo, gain) in [(0.0, 0.055), (0.75, 0.022), (1.5, 0.009)] {
                note(start + echo, freq(n), t.note_len, gain, t.note_attack);
            }
        }
        let length = (t.bar * t.chords.len() as f32 * RATE as f32) as usize;
        Composer { buf: vec![0.0; length], notes, ready: 0 }
    }

    /// Works out up to `samples` more; true when the tune is finished.
    fn work(&mut self, samples: usize) -> bool {
        let Some(note) = self.notes.last() else { return true };
        let to = (self.ready + samples).min(note.count());
        note.add(&mut self.buf, self.ready..to);
        self.ready = to;
        if to == note.count() {
            self.notes.pop();
            self.ready = 0;
        }
        self.notes.is_empty()
    }

    fn finish(mut self) -> Vec<f32> {
        while !self.work(usize::MAX / 2) {}
        self.buf.iter_mut().for_each(|s| *s *= 1.8);
        self.buf
    }
}

/// A tune on its way: composed on another thread or, in the browser, which has
/// none for us, between frames.
#[cfg(not(target_arch = "wasm32"))]
struct Pending(std::sync::mpsc::Receiver<Vec<u8>>);

#[cfg(not(target_arch = "wasm32"))]
impl Pending {
    fn new(track: usize) -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(wav(&Composer::new(track).finish()));
        });
        Pending(rx)
    }

    async fn poll(&mut self) -> Option<Option<Sound>> {
        let bytes = self.0.try_recv().ok()?;
        Some(load(bytes).await)
    }
}

#[cfg(target_arch = "wasm32")]
enum Pending {
    Composing(Composer),
    /// The browser decodes in the background; waiting here would skip frames.
    Decoding(macroquad::experimental::coroutines::Coroutine<Option<Sound>>),
}

#[cfg(target_arch = "wasm32")]
impl Pending {
    fn new(track: usize) -> Self {
        Pending::Composing(Composer::new(track))
    }

    async fn poll(&mut self) -> Option<Option<Sound>> {
        use macroquad::experimental::coroutines::start_coroutine;
        match self {
            Pending::Composing(composer) => {
                if composer.work(50_000) {
                    let done = std::mem::replace(composer, Composer { buf: Vec::new(), notes: Vec::new(), ready: 0 });
                    *self = Pending::Decoding(start_coroutine(load(wav(&done.finish()))));
                }
                None
            }
            Pending::Decoding(sound) => sound.retrieve(),
        }
    }
}

/// Seconds before the game moves on to the next tune by itself.
const ROTATE_AFTER: f32 = 180.0;
const FADE: f32 = 3.0;

pub struct Audio {
    pick: Option<Sound>,
    place: Option<Sound>,
    click: Option<Sound>,
    clear: Vec<Sound>,
    /// The tune that is playing and the one fading out under it.
    music: Option<Sound>,
    fading: Option<Sound>,
    fade: f32,
    volume: f32,
    muted: bool,
    track: usize,
    elapsed: f32,
    pending: Option<Pending>,
}

async fn load(bytes: Vec<u8>) -> Option<Sound> {
    audio::load_sound_from_bytes(&bytes).await.ok()
}

impl Audio {
    pub async fn new(volume: f32, track: usize) -> Self {
        let mut clear = Vec::new();
        // Pitch climbs gently with the combo, staying in a comfortable range.
        for base in [60, 62, 64, 67, 69, 72] {
            clear.extend(load(jingle(&[base, base + 4, base + 7], 0.08, 0.6, 0.11)).await);
        }
        let mut audio = Audio {
            pick: load(tone(&[57], 0.0, 0.35, 0.035, 0.08)).await,
            // Setting a block down: a low, airy chord that swells and fades.
            place: load(tone(&[48, 55, 64], 0.015, 0.8, 0.045, 0.09)).await,
            click: load(tone(&[64], 0.0, 0.16, 0.06, 0.03)).await,
            clear,
            music: None,
            fading: None,
            fade: 1.0,
            volume,
            muted: false,
            track: 0,
            elapsed: 0.0,
            pending: None,
        };
        audio.select(track);
        audio
    }

    pub fn track(&self) -> usize {
        self.track
    }

    /// Start composing a tune; it fades in when ready, so no frame ever waits.
    pub fn select(&mut self, track: usize) {
        self.track = track % TRACKS;
        self.elapsed = 0.0;
        self.pending = Some(Pending::new(self.track));
    }

    pub async fn update(&mut self, dt: f32) {
        let ready = match &mut self.pending {
            Some(pending) => pending.poll().await,
            None => None,
        };
        if let Some(sound) = ready {
            self.pending = None;
            if let Some(old) = self.fading.take() {
                audio::stop_sound(&old);
            }
            self.fading = self.music.take();
            self.music = sound;
            self.fade = 0.0;
            if let Some(m) = &self.music {
                audio::play_sound(m, PlaySoundParams { looped: true, volume: 0.0 });
            }
            self.apply_volume();
        }
        if self.fade < 1.0 {
            self.fade = (self.fade + dt / FADE).min(1.0);
            self.apply_volume();
            if self.fade >= 1.0 {
                if let Some(old) = self.fading.take() {
                    audio::stop_sound(&old);
                }
            }
        }
        self.elapsed += dt;
        if self.elapsed >= ROTATE_AFTER && self.pending.is_none() {
            self.select(self.track + 1);
        }
    }

    fn apply_volume(&self) {
        let v = if self.muted { 0.0 } else { self.volume };
        if let Some(m) = &self.music {
            audio::set_sound_volume(m, v * self.fade);
        }
        if let Some(m) = &self.fading {
            audio::set_sound_volume(m, v * (1.0 - self.fade));
        }
    }

    pub fn set_music(&mut self, volume: f32) {
        self.volume = volume;
        self.apply_volume();
    }

    /// Silence while the app is in the background.
    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        self.apply_volume();
    }

    fn play(sound: &Option<Sound>, volume: f32) {
        if let Some(s) = sound {
            if volume > 0.0 {
                audio::play_sound(s, PlaySoundParams { looped: false, volume });
            }
        }
    }

    pub fn pick(&self, v: f32) {
        Self::play(&self.pick, v);
    }
    pub fn place(&self, v: f32) {
        Self::play(&self.place, v);
    }
    pub fn click(&self, v: f32) {
        Self::play(&self.click, v);
    }
    pub fn clear(&self, combo: u32, v: f32) {
        let i = (combo.saturating_sub(1) as usize).min(self.clear.len().saturating_sub(1));
        if let Some(s) = self.clear.get(i) {
            if v > 0.0 {
                audio::play_sound(s, PlaySoundParams { looped: false, volume: v });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tune_is_quiet_and_loops_without_a_click() {
        for track in 0..TRACKS {
            let m = Composer::new(track).finish();
            let peak = m.iter().fold(0f32, |a, s| a.max(s.abs()));
            let jump = m
                .windows(2)
                .fold((m[0] - m[m.len() - 1]).abs(), |a, w| a.max((w[1] - w[0]).abs()));
            println!("tune {track}: peak {peak:.2}, largest step {jump:.3}");
            assert!(peak < 0.7 && jump < 0.1);
            // Set KUBIKO_MUSIC=folder to listen to the tunes.
            if let Ok(dir) = std::env::var("KUBIKO_MUSIC") {
                std::fs::write(format!("{dir}/kubiko-music-{}.wav", track + 1), wav(&m)).unwrap();
            }
        }
    }
}
