//! Finds, downloads and installs new versions from the project's releases.
//!
//! Every release carries `update.txt`, written by tools/release.py: the
//! version, the size and SHA-256 of each file, and what is new. Nothing about
//! the player is sent. Downloads run in the background: a finished file appears
//! under its name, a failed one leaves `<name>.err`.

use crate::platform;
use std::path::PathBuf;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const RELEASES: &str = "https://github.com/PrlChupa/Kubiko/releases";
const FILE: &str = if cfg!(target_os = "android") { "Kubiko.apk" } else { "Kubiko.exe" };
const CHANGELOG: &str = include_str!("../CHANGELOG.md");

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    pub notes: String,
    size: u64,
    sha256: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// Nothing newer is known.
    Idle,
    Checking,
    Available,
    Loading,
    Installing,
    Failed,
}

pub struct Updater {
    pub state: State,
    pub release: Option<Release>,
    /// The file being downloaded; every attempt gets its own.
    path: PathBuf,
    attempt: u32,
    wait: f32,
    /// The new version has been started and this one must close.
    pub restart: bool,
}

/// `1.2.3` as numbers; anything else is not a version.
fn number(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.split('.');
    let mut next = || parts.next()?.parse().ok();
    let n = [next()?, next()?, next()?];
    // Written back, so that only plain digits ever get into a download address.
    (format!("{}.{}.{}", n[0], n[1], n[2]) == version).then_some(n)
}

fn parse(text: &str, file: &str) -> Option<Release> {
    let version = text.lines().find_map(|l| l.strip_prefix("version "))?.trim();
    number(version)?;
    let mut entry = text.lines().find_map(|l| l.strip_prefix(file))?.split_whitespace();
    let size = entry.next()?.parse().ok()?;
    let sha256 = entry.next().filter(|h| h.len() == 64)?.to_ascii_lowercase();
    let notes = text.lines().filter(|l| l.starts_with("- ")).collect::<Vec<_>>().join("\n");
    Some(Release { version: version.into(), notes, size, sha256 })
}

/// What this very version brought.
pub fn own_notes() -> String {
    CHANGELOG
        .split("\n## ")
        .find(|part| part.lines().next().is_some_and(|l| l.trim() == VERSION))
        .map(|part| part.lines().filter(|l| l.starts_with("- ")).collect::<Vec<_>>().join("\n"))
        .unwrap_or_default()
}

/// Notes are written as `- по-русски / in English`.
pub fn in_language(notes: &str, code: &str) -> Vec<String> {
    let pick = |line: &str| {
        let line = line.trim_start_matches("- ").trim();
        let (ru, en) = line.split_once(" / ").unwrap_or((line, line));
        if code == "ru" { ru } else { en }.to_string()
    };
    notes.lines().map(pick).collect()
}

impl Updater {
    pub fn new() -> Self {
        platform::remove_old_updates();
        Updater { state: State::Idle, release: None, path: PathBuf::new(), attempt: 0, wait: 0.0, restart: false }
    }

    fn fetch(&mut self, url: &str) {
        self.attempt += 1;
        self.wait = 0.0;
        match platform::update_file(self.attempt) {
            Some(path) => {
                self.path = path;
                platform::download(url, &self.path);
            }
            None => self.state = State::Failed,
        }
    }

    pub fn check(&mut self) {
        if self.state == State::Idle && platform::CAN_UPDATE {
            self.state = State::Checking;
            self.fetch(&format!("{RELEASES}/latest/download/update.txt"));
        }
    }

    pub fn install(&mut self) {
        if !matches!(self.state, State::Available | State::Failed) {
            return;
        }
        let Some(release) = &self.release else { return };
        let url = format!("{RELEASES}/download/v{}/{FILE}", release.version);
        self.state = State::Loading;
        self.fetch(&url);
    }

    /// Forget the running download; the offer itself stays.
    pub fn cancel(&mut self) {
        if matches!(self.state, State::Loading | State::Failed) {
            self.state = State::Available;
        }
    }

    pub fn progress(&self) -> f32 {
        let Some(release) = &self.release else { return 0.0 };
        let part = std::fs::metadata(with(&self.path, "part")).map_or(0, |m| m.len());
        match self.state {
            State::Installing => 1.0,
            _ => (part as f32 / release.size.max(1) as f32).min(1.0),
        }
    }

    pub fn poll(&mut self, dt: f32) {
        if !matches!(self.state, State::Checking | State::Loading | State::Installing) {
            return;
        }
        self.wait += dt;
        if self.wait < 0.15 {
            return;
        }
        self.wait = 0.0;
        if let Ok(reason) = std::fs::read_to_string(with(&self.path, "err")) {
            let _ = std::fs::remove_file(with(&self.path, "err"));
            self.state = match self.state {
                // No network is no news.
                State::Checking => State::Idle,
                State::Installing if reason == "cancelled" => State::Available,
                _ => State::Failed,
            };
            return;
        }
        if self.state == State::Installing {
            return;
        }
        let Ok(data) = std::fs::read(&self.path) else { return };
        if self.state == State::Checking {
            let _ = std::fs::remove_file(&self.path);
            let release = parse(&String::from_utf8_lossy(&data), FILE);
            self.release = release.filter(|r| number(&r.version) > number(VERSION));
            self.state = if self.release.is_some() { State::Available } else { State::Idle };
            return;
        }
        let whole = self.release.as_ref().is_some_and(|r| r.sha256 == sha256(&data));
        self.state = State::Failed;
        if whole {
            if let Some(restart) = platform::install(&self.path) {
                self.state = State::Installing;
                self.restart = restart;
            }
        }
    }
}

/// `path` with one more extension.
pub fn with(path: &std::path::Path, extension: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(extension);
    name.into()
}

/// FIPS 180-4.
fn sha256(data: &[u8]) -> String {
    // Fractional parts of the cube and square roots of the first primes.
    let primes = || (2u64..).filter(|n| (2..*n).take_while(|d| d * d <= *n).all(|d| n % d != 0));
    let root = |p: u64, power: u32| {
        // The integer root of p * 2^(32 * power), found bit by bit.
        let target = (p as u128) << (32 * power);
        let mut r = 0u128;
        for bit in (0..36).rev() {
            let next = r | 1 << bit;
            if next.pow(power) <= target {
                r = next;
            }
        }
        r as u32
    };
    let k: Vec<u32> = primes().take(64).map(|p| root(p, 3)).collect();
    let mut h: Vec<u32> = primes().take(8).map(|p| root(p, 2)).collect();
    let mut message = data.to_vec();
    message.push(0x80);
    // Room for the length in the last eight bytes.
    message.resize((message.len() + 8).next_multiple_of(64), 0);
    let end = message.len() - 8;
    message[end..].copy_from_slice(&(data.len() as u64 * 8).to_be_bytes());
    for block in message.chunks(64) {
        let mut w: Vec<u32> = block.chunks(4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])).collect();
        for i in 16..64 {
            let (a, b) = (w[i - 15], w[i - 2]);
            let s0 = a.rotate_right(7) ^ a.rotate_right(18) ^ (a >> 3);
            let s1 = b.rotate_right(17) ^ b.rotate_right(19) ^ (b >> 10);
            w.push(w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1));
        }
        let mut v = [0u32; 8];
        v.copy_from_slice(&h);
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(k[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            v.rotate_right(1);
            v[4] = v[4].wrapping_add(t1);
            v[0] = t1.wrapping_add(s0).wrapping_add(maj);
        }
        for (h, v) in h.iter_mut().zip(v) {
            *h = h.wrapping_add(v);
        }
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksums_match_the_standard() {
        assert_eq!(sha256(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(
            sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        // Every padding length must work, not just these.
        let lengths: std::collections::HashSet<String> = (0..130).map(|n| sha256(&vec![b'a'; n])).collect();
        assert_eq!(lengths.len(), 130);
        assert_eq!(sha256(&[b'a'; 64]), "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb");
    }

    #[test]
    fn only_a_newer_and_well_formed_version_counts() {
        let hash = "a".repeat(64);
        let text = format!("version 1.10.0\nKubiko.exe 5 {hash}\nKubiko.apk 7 {hash}\n- раз / one\n");
        let r = parse(&text, "Kubiko.apk").unwrap();
        assert_eq!((r.version.as_str(), r.size), ("1.10.0", 7));
        assert!(number("1.10.0") > number("1.9.9"));
        assert!(parse("<html>not found</html>", "Kubiko.exe").is_none());
        for bad in ["1.0", "1.0.0/../x", "1.0.+1", "01.0.0", "1.0.0.0x"] {
            assert_eq!(number(bad), None, "{bad}");
        }
    }

    #[test]
    fn this_version_has_notes_in_both_languages() {
        let notes = own_notes();
        assert!(!notes.is_empty(), "add {VERSION} to CHANGELOG.md");
        assert_ne!(in_language(&notes, "ru"), in_language(&notes, "en"));
    }
}
