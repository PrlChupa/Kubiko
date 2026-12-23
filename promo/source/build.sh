#!/bin/sh
# Renders the promo film: real games replayed by a patched copy of the game.
# Needs Rust, FFmpeg and Python with NumPy. The patch fits version 0.9.0:
#   git checkout v0.9.0 -- src   (then restore with: git checkout main -- src)
# STILLS=0,60,120 renders only those frames, as raw RGBA pictures.
set -e
cd "$(dirname "$0")/../.."
ROOT=$PWD; FILM=target/film
mkdir -p $FILM/stills $FILM/data/kubiko
cp -r Cargo.toml Cargo.lock CHANGELOG.md build.rs src assets windows promo/source/film.rs promo/source/score.py $FILM/
mv $FILM/film.rs $FILM/src/film.rs
cd $FILM
patch -p1 --binary < "$ROOT/promo/source/engine.patch" 2>/dev/null || patch -p1 < "$ROOT/promo/source/engine.patch"
cargo build --release --target-dir build
# A separate profile: the player's own saves stay untouched.
printf 'updates=0\nmusic=0\nsounds=0\n' > data/kubiko/save.txt
export APPDATA="$PWD/data" XDG_DATA_HOME="$PWD/data" EVENTS=events.txt
if [ -n "$STILLS" ]; then OUT=stills ./build/release/kubiko; exit; fi
OUT=silent.mp4 ./build/release/kubiko
python score.py
ffmpeg -y -v error -i silent.mp4 -i score.wav -af "volume=-2dB,alimiter=limit=0.79:attack=2:release=60:level=disabled:latency=1" \
  -map 0:v -map 1:a -c:v copy -c:a aac -b:a 256k -t 20 -movflags +faststart -metadata title=Kubiko "$ROOT/promo/Kubiko-promo.mp4"
