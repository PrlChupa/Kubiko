"""Original score and effects for the film, in the voice of the game's own synthesizer."""
import json, sys, wave
import numpy as np
SR = 48000; LEN = 20.0; N = int(SR * LEN); BEAT = .5
rng = np.random.default_rng(7)
bus = {k: np.zeros((N + SR * 4, 2)) for k in ('pad', 'tune', 'drum', 'fx')}
hz = lambda m: 440 * 2 ** ((m - 69) / 12)

def put(b, at, mono, gain=1., pan=0.):
    i = int(round(at * SR)); mono = mono[max(0, -i):]; i = max(i, 0)
    n = min(len(mono), len(bus[b]) - i)
    if n > 0:
        a = (pan + 1) * np.pi / 4
        bus[b][i:i + n, 0] += mono[:n] * gain * np.cos(a) * 1.41
        bus[b][i:i + n, 1] += mono[:n] * gain * np.sin(a) * 1.41

def note(f, length, attack, bright=.08):
    """The game's note(): a warm, almost pure tone."""
    t = np.arange(int(length * SR)) / SR
    rise = .5 - .5 * np.cos(np.pi * np.minimum(t / attack, 1))
    ph = 2 * np.pi * f * t
    return rise * (1 - t / length) ** 2 * (np.sin(ph) + bright * np.sin(2 * ph) + bright * .35 * np.sin(3 * ph))

def noise(length, lo, hi, env):
    n = int(length * SR); s = np.fft.rfft(rng.standard_normal(n)); f = np.fft.rfftfreq(n, 1 / SR)
    s *= np.exp(-(np.maximum(lo - f, 0) / (lo * .3)) ** 2) * np.exp(-(np.maximum(f - hi, 0) / (hi * .3)) ** 2)
    x = np.fft.irfft(s, n); return x / np.abs(x).max() * env(np.linspace(0, 1, n))

def kick(gain, at):
    t = np.arange(int(.32 * SR)) / SR
    f = 48 + 75 * np.exp(-t * 34)
    put('drum', at, np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-t * 13) * np.minimum(t / .002, 1), gain)

# "Evening", the first tune of the game, one chord a bar.
C = [[48,55,59,64],[45,52,55,60],[41,48,52,57],[43,50,57,59],[45,52,55,60],[41,48,52,57],[48,55,59,64],[43,50,55,62]]
chord = lambda t: C[min(int(t / 2), 7)]
for bar in range(8):
    c = C[bar]; length = 3.0 if bar < 7 else 1.6
    for j, n in enumerate(c):
        put('pad', bar * 2 - (.12 if bar else 0), note(hz(n), length, .35 if bar else .02), .085, -.5 + j * .33)
        put('pad', bar * 2 - (.12 if bar else 0), note(hz(n) * 1.004, length, .4 if bar else .03), .06, .5 - j * .33)
# Plucks: eighths, sixteenths once the combos start, silent for the rest at 15.0.
step = 0; t = 0.
while t < 15.0 - 1e-6:
    c = chord(t); k = int(round(t / .125))
    dense = t >= 8
    if k % (1 if dense else 2) == 0:
        n = c[[1,2,3,2,1,3,2,3][(k // (1 if dense else 2)) % 8]] + 12 + (12 if k % 8 == 6 else 0)
        put('tune', t, note(hz(n), .5, .007, .16), .085 if k % 2 == 0 else .045, .45 * np.sin(k * 1.7))
    t += .125
# A tune that climbs with the picture.
for at, n in [(1,76),(1.75,79),(2.5,76),(3,72),(3.5,74), (5,69),(5.75,72),(6.5,74),(7,71),(7.5,74),
              (8.5,76),(9,79),(9.5,76),(10,77),(10.5,81),(11,79),(11.5,84), (12,79),(12.5,81),(13,83),(13.5,84),(14,86),(14.5,88)]:
    for e, g in ((0, .1), (.375, .035), (.75, .014)):
        put('tune', at + e, note(hz(n), .9, .012, .12), g, .3 * (-1) ** round(e / .375))
for at in np.arange(1, 15, .5):
    c = chord(at); b = int(round(at / .5))
    put('drum', at, note(hz(c[0] - 12 if c[0] > 44 else c[0]), .42, .008, .3), .2)
    if at < 4 and b % 2: continue
    kick(.42 if at >= 8 else .34, at)
for at in np.arange(8, 15, .125):
    k = int(round(at / .125)); put('drum', at, noise(.05, 7000, 14000, lambda x: (1 - x) ** 4), [.012,.02,.045,.02][k % 4], .25)
for at in np.arange(5.5, 15, 1): put('drum', at, noise(.16, 1200, 6000, lambda x: (1 - x) ** 5), .1, -.1)

ev = [json.loads(l) for l in open('events.txt')]
SCALE = [60, 64, 67, 72, 76, 79]
n_clear = 0
for e in ev:
    at = e['t']
    if e['kind'] == 'pick':
        put('fx', at, note(hz(57), .3, .05), .06); continue
    for j, n in enumerate((48, 55, 64)): put('fx', at - .012 + j * .012, note(hz(n), .5, .012, .2), .09)
    put('fx', at - .004, noise(.05, 300, 1800, lambda x: (1 - x) ** 5), .16)
    if e['cleared']:
        # The game's clearing chord on the notes of the bar, then crumbling blocks.
        big = e['cleared'] >= 24; top = sorted(chord(at) if at < 15.4 else [48, 55, 60, 64])[1:]
        for j, n in enumerate(top + [top[0] + 12] + ([top[1] + 12, top[2] + 12] if big else [])):
            put('fx', at + j * .055, note(hz(n + 12), .8, .01, .12), .1, -.4 + j * .16)
        for j in range(min(e['cleared'], 40)):
            put('fx', at + .03 + .32 * rng.random(), noise(.035, 1500, 7000, lambda x: (1 - x) ** 4), .03 * rng.random() + .012, rng.uniform(-.8, .8))
        if big:
            put('fx', at, noise(.7, 60, 420, lambda x: np.minimum(x / .01, 1) * (1 - x) ** 4), .3); kick(.5, at)
for at in (12, 12.5, 13, 13.5, 14, 14.5):
    put('fx', at - .05, noise(.36, 900, 5000, lambda x: np.sin(np.pi * x ** .6) ** 2), .06, -.6 + (at - 12) * .48)
# Everything falls into the logo.
put('fx', 16.05, noise(.95, 500, 6500, lambda x: x ** 2.2 * np.minimum((1 - x) / .03, 1)), .15)
for j, (x, n) in enumerate(((16.33, 60), (16.45, 64), (16.57, 67), (16.69, 71))): put('tune', x, note(hz(n + 12), .5, .008, .15), .09, -.4 + j * .27)
kick(.62, 17.0); put('fx', 17.0, noise(.9, 60, 380, lambda x: np.minimum(x / .008, 1) * (1 - x) ** 4), .26)
for j, n in enumerate((36, 48, 55, 60, 64, 71)): put('pad', 17.0, note(hz(n), 2.95, .012, .1), .13, -.5 + j * .2)
for at, n in ((17.0, 76), (17.5, 79), (18.0, 84)):
    for e, g in ((0, .12), (.375, .045), (.75, .018)): put('tune', at + e, note(hz(n), 1.9 - e, .012, .12), g, .3 * (-1) ** round(e / .375))

# Pads breathe with the kick; a small room around everything but the low end.
duck = np.ones(N + SR * 4)
for at in np.arange(4, 15, .5):
    i = int(at * SR); n = int(.3 * SR); duck[i:i + n] = np.minimum(duck[i:i + n], .55 + .45 * np.linspace(0, 1, n) ** .7)
bus['pad'] *= duck[:, None]
wet = bus['tune'] * .8 + bus['fx'] * .5 + bus['pad'] * .3
n = int(1.3 * SR); ir = rng.standard_normal((n, 2)) * np.exp(-np.arange(n) / SR * 5.5)[:, None]; ir[:int(.012 * SR)] = 0
F = lambda x, m: np.fft.rfft(x, m, axis=0)
m = 2 ** 21; spec = F(ir, m); fr = np.fft.rfftfreq(m, 1 / SR)[:, None]; spec *= (fr > 250) * np.exp(-(fr / 5500) ** 2)
room = np.fft.irfft(F(wet, m) * spec, m, axis=0)[:len(wet)]; room *= .22 * np.sqrt((wet ** 2).mean() / (room ** 2).mean())
mix = (sum(bus.values()) + room)[:N]
mix = np.tanh(mix * 1.5) / 1.5
mix[-int(.35 * SR):] *= np.linspace(1, 0, int(.35 * SR))[:, None] ** 1.5
mix *= .89 / np.abs(mix).max()
with wave.open('score.wav', 'wb') as w:
    w.setnchannels(2); w.setsampwidth(2); w.setframerate(SR); w.writeframes((mix * 32767).astype('<i2').tobytes())
