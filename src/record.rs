//! Optional log of a game for studying how it plays. Off unless the
//! `KUBIKO_LOG` variable names a file; nothing ever leaves the computer.
//!
//! Lines are `milliseconds|event|details|state`, where the state is the game
//! before the event, as in a save file.

use crate::game::Game;
use std::fs::File;
use std::io::Write;
use std::time::Instant;

pub struct Recorder {
    file: Option<File>,
    start: Instant,
}

impl Recorder {
    pub fn new() -> Self {
        let file = std::env::var_os("KUBIKO_LOG")
            .and_then(|path| File::options().create(true).append(true).open(path).ok());
        Recorder { file, start: Instant::now() }
    }

    pub fn log(&mut self, event: &str, details: &str, game: &Game) {
        if let Some(file) = &mut self.file {
            let ms = self.start.elapsed().as_millis();
            let _ = writeln!(file, "{ms}|{event}|{details}|{}", game.serialize());
        }
    }
}
