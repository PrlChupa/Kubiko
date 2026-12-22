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

/// Add a warm, almost pure tone. Notes past the end wrap around so loops are seamless.
fn note(buf: &mut [f32], start: f32, freq: f32, len: f32, gain: f32, attack: f32) {
    let first = (start * RATE as f32) as usize;
    let count = (len * RATE as f32) as usize;
    for i in 0..count {
        let t = i as f32 / RATE as f32;
        // Smooth rise and fall: no clicks and nothing that sounds struck.
        let rise = 0.5 - 0.5 * (std::f32::consts::PI * (t / attack).min(1.0)).cos();
        let env = rise * (1.0 - t / len).powi(2);
        let phase = TAU * freq * t;
        let v = phase.sin() + 0.08 * (2.0 * phase).sin();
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
        note(&mut buf, i as f32 * step, freq(n), len, gain, 0.018);
    }
    wav(&buf)
}

/// A slow ambient loop: long chords that melt into each other and a few
/// quiet melody notes with an echo. No drums, no steady arpeggio.
fn music_samples() -> Vec<f32> {
    const BAR: f32 = 6.0;
    const CHORDS: [[i32; 4]; 8] = [
        [48, 55, 59, 64], // Cmaj7
        [45, 52, 55, 60], // Am7
        [41, 48, 52, 57], // Fmaj7
        [43, 50, 57, 59], // G add9
        [40, 47, 50, 55], // Em7
        [45, 52, 55, 60], // Am7
        [38, 45, 48, 53], // Dm7
        [43, 50, 55, 60], // Gsus4
    ];
    // (bar, seconds into the bar, note), all from the pentatonic scale.
    const MELODY: [(u8, f32, i32); 14] = [
        (0, 1.5, 76), (0, 3.5, 79), (1, 2.0, 72), (2, 1.0, 69), (2, 4.0, 72), (3, 2.5, 74),
        (4, 1.5, 71), (4, 4.0, 67), (5, 2.0, 69), (5, 4.5, 72), (6, 1.5, 74), (6, 3.5, 69),
        (7, 1.0, 67), (7, 3.5, 74),
    ];
    let mut buf = vec![0.0; (BAR * CHORDS.len() as f32 * RATE as f32) as usize];
    for (bar, chord) in CHORDS.iter().enumerate() {
        let start = bar as f32 * BAR;
        for &n in chord {
            // Two slightly detuned voices give a slow shimmer.
            note(&mut buf, start, freq(n), BAR * 1.6, 0.045, 2.5);
            note(&mut buf, start, freq(n) * 1.003, BAR * 1.6, 0.03, 3.0);
        }
    }
    for (bar, at, n) in MELODY {
        let start = bar as f32 * BAR + at;
        for (echo, gain) in [(0.0, 0.055), (0.75, 0.022), (1.5, 0.009)] {
            note(&mut buf, start + echo, freq(n), 2.8, gain, 0.12);
        }
    }
    buf.iter_mut().for_each(|s| *s *= 1.8);
    buf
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
        // Pitch climbs gently with the combo, staying in a comfortable range.
        for base in [60, 62, 64, 67, 69, 72] {
            clear.extend(load(jingle(&[base, base + 4, base + 7], 0.08, 0.6, 0.11)).await);
        }
        let music = load(wav(&music_samples())).await;
        if let Some(m) = &music {
            audio::play_sound(m, PlaySoundParams { looped: true, volume: music_volume });
        }
        Audio {
            music,
            pick: load(jingle(&[67], 0.0, 0.12, 0.07)).await,
            place: load(jingle(&[52], 0.0, 0.18, 0.2)).await,
            click: load(jingle(&[64], 0.0, 0.12, 0.09)).await,
            rescue: load(jingle(&[55, 60, 64, 67], 0.12, 0.9, 0.11)).await,
            over: load(jingle(&[64, 60, 57], 0.28, 0.9, 0.12)).await,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_is_quiet_and_loops_without_a_click() {
        let m = music_samples();
        let peak = m.iter().fold(0f32, |a, s| a.max(s.abs()));
        let jump = m.windows(2).fold((m[0] - m[m.len() - 1]).abs(), |a, w| a.max((w[1] - w[0]).abs()));
        println!("peak {peak:.2}, largest step {jump:.3}");
        assert!(peak < 0.7 && jump < 0.1);
        // Set KUBIKO_MUSIC=file.wav to listen to the loop.
        if let Ok(path) = std::env::var("KUBIKO_MUSIC") {
            std::fs::write(path, wav(&m)).unwrap();
        }
    }
}
