//! Every sound is synthesized at startup, so the game ships no audio files.

use macroquad::audio::{self, PlaySoundParams, Sound};

const RATE: u32 = 44_100;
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

/// Add a soft bell-like note; notes past the end wrap around so loops are seamless.
fn note(buf: &mut [f32], start: f32, freq: f32, len: f32, gain: f32, attack: f32) {
    let first = (start * RATE as f32) as usize;
    let count = (len * RATE as f32) as usize;
    for i in 0..count {
        let t = i as f32 / RATE as f32;
        let env = (t / attack).min(1.0) * (1.0 - t / len).powi(2);
        let phase = TAU * freq * t;
        let v = phase.sin() + 0.25 * (2.0 * phase).sin() + 0.08 * (3.0 * phase).sin();
        let j = (first + i) % buf.len();
        buf[j] += v * env * gain;
    }
}

fn freq(midi: i32) -> f32 {
    440.0 * 2f32.powf((midi - 69) as f32 / 12.0)
}

fn jingle(notes: &[i32], step: f32, len: f32, gain: f32) -> Vec<u8> {
    let total = step * notes.len() as f32 + len;
    let mut buf = vec![0.0; (total * RATE as f32) as usize];
    for (i, &n) in notes.iter().enumerate() {
        note(&mut buf, i as f32 * step, freq(n), len, gain, 0.005);
    }
    wav(&buf)
}

fn music_loop() -> Vec<u8> {
    const BEAT: f32 = 0.5;
    // Fmaj7, Em7, Dm7, Cmaj7: two bars each.
    const CHORDS: [[i32; 4]; 4] = [[53, 57, 60, 64], [52, 55, 59, 62], [50, 53, 57, 60], [48, 52, 55, 59]];
    const ARP: [usize; 8] = [0, 2, 1, 3, 2, 1, 3, 2];
    let mut buf = vec![0.0; (BEAT * 32.0 * RATE as f32) as usize];
    for (c, chord) in CHORDS.iter().enumerate() {
        let start = c as f32 * BEAT * 8.0;
        for &n in chord {
            note(&mut buf, start, freq(n), BEAT * 9.0, 0.07, 0.8);
        }
        note(&mut buf, start, freq(chord[0] - 12), BEAT * 8.0, 0.12, 0.05);
        for step in 0..8 {
            let n = chord[ARP[(step + c) % 8]] + 24;
            note(&mut buf, start + step as f32 * BEAT, freq(n), 0.9, 0.07, 0.01);
        }
    }
    wav(&buf)
}

pub struct Audio {
    music: Option<Sound>,
    pick: Option<Sound>,
    place: Option<Sound>,
    click: Option<Sound>,
    rescue: Option<Sound>,
    over: Option<Sound>,
    clear: Vec<Sound>,
}

async fn load(bytes: Vec<u8>) -> Option<Sound> {
    audio::load_sound_from_bytes(&bytes).await.ok()
}

impl Audio {
    pub async fn new(music_volume: f32) -> Self {
        let mut clear = Vec::new();
        // Pitch climbs with the combo.
        for base in [72, 74, 76, 79, 81, 84] {
            clear.extend(load(jingle(&[base, base + 4, base + 7, base + 12], 0.055, 0.35, 0.22)).await);
        }
        let music = load(music_loop()).await;
        if let Some(m) = &music {
            audio::play_sound(m, PlaySoundParams { looped: true, volume: music_volume });
        }
        Audio {
            music,
            pick: load(jingle(&[84], 0.0, 0.07, 0.18)).await,
            place: load(jingle(&[60, 67], 0.02, 0.12, 0.3)).await,
            click: load(jingle(&[79], 0.0, 0.09, 0.2)).await,
            rescue: load(jingle(&[60, 64, 67, 72, 76, 79], 0.07, 0.5, 0.2)).await,
            over: load(jingle(&[67, 63, 60, 55], 0.18, 0.6, 0.22)).await,
            clear,
        }
    }

    pub fn set_music(&self, volume: f32) {
        if let Some(m) = &self.music {
            audio::set_sound_volume(m, volume);
        }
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
    pub fn rescue(&self, v: f32) {
        Self::play(&self.rescue, v);
    }
    pub fn over(&self, v: f32) {
        Self::play(&self.over, v);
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
