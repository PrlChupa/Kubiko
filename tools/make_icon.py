"""Regenerates every icon from one description: python tools/make_icon.py
Set WINDRES=/path/to/llvm-windres to also rebuild the Windows resource object."""
import os, pathlib, struct, subprocess, zlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
TOP, BOTTOM = (0x22, 0x1D, 0x45), (0x0F, 0x0C, 0x22)
MINT, GOLD, IRIS, WHITE = (0x3A, 0xDB, 0xBC), (0xFF, 0xCB, 0x5E), (0x7C, 0x74, 0xF0), (255, 255, 255)
# The game in one picture, on a 108-unit canvas: a block drops into the last
# free slot of a row. (x, y, width, height, radius, color, opacity)
ITEMS = [
    (25.5, 45.5, 17, 17, 4.5, IRIS, 1),
    (25.5, 65.5, 17, 17, 4.5, MINT, 1),
    (45.5, 65.5, 17, 17, 4.5, MINT, 1),
    (65.5, 65.5, 17, 17, 4.5, WHITE, 0.14),  # the empty slot
    (65.5, 38, 17, 17, 4.5, GOLD, 1),        # the falling block
    (68.5, 27, 3, 8, 1.5, GOLD, 0.55),       # its trail
    (76.5, 24, 3, 11, 1.5, GOLD, 0.55),
]
FIT = 0.84  # keeps the corners inside round launcher masks


def fitted():
    for x, y, w, h, r, c, a in ITEMS:
        yield 54 + (x - 54) * FIT, 54 + (y - 54) * FIT, w * FIT, h * FIT, r * FIT, c, a


def inside(x, y, left, top, w, h, r):
    dx = max(left + r - x, 0, x - (left + w - r))
    dy = max(top + r - y, 0, y - (top + h - r))
    return dx * dx + dy * dy <= r * r


def render(n):
    """RGBA pixels of the desktop icon: the middle 80 units on a rounded square."""
    rows, k = [], 4
    for py in range(n):
        row = bytearray()
        for px in range(n):
            acc, hits = [0, 0, 0], 0
            for sy in range(k):
                for sx in range(k):
                    x = 14 + 80 * (px + (sx + 0.5) / k) / n
                    y = 14 + 80 * (py + (sy + 0.5) / k) / n
                    if not inside(x, y, 14, 14, 80, 80, 18):
                        continue
                    t = (y - 14) / 80
                    color = [a + (b - a) * t for a, b in zip(TOP, BOTTOM)]
                    for left, top, w, h, r, c, a in fitted():
                        if inside(x, y, left, top, w, h, r):
                            color = [old + (new - old) * a for old, new in zip(color, c)]
                    acc = [a + b for a, b in zip(acc, color)]
                    hits += 1
            row += bytes(round(a / hits) if hits else 0 for a in acc)
            row.append(round(255 * hits / (k * k)))
        rows.append(bytes(row))
    return rows


def png(rows):
    def chunk(tag, data):
        return struct.pack('>I', len(data)) + tag + data + struct.pack('>I', zlib.crc32(tag + data))
    n = len(rows)
    return (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', n, n, 8, 6, 0, 0, 0))
            + chunk(b'IDAT', zlib.compress(b''.join(b'\0' + r for r in rows), 9)) + chunk(b'IEND', b''))


def ico(sizes):
    images = [png(render(n)) for n in sizes]
    head, offset = struct.pack('<HHH', 0, 1, len(sizes)), 6 + 16 * len(sizes)
    for n, data in zip(sizes, images):
        head += struct.pack('<BBBBHHII', n % 256, n % 256, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
    return head + b''.join(images)


def write(path, data):
    path = ROOT / path
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data.encode() if isinstance(data, str) else data)


hexa = lambda c: '#%02X%02X%02X' % c
for n in (16, 32, 64):  # window and taskbar icon
    write(f'assets/icon/{n}.rgba', b''.join(render(n)))
write('assets/icon/preview.png', png(render(256)))
write('windows/kubiko.ico', ico([16, 24, 32, 48, 64, 128, 256]))
write('windows/kubiko.rc', '1 ICON "kubiko.ico"\n')
if os.environ.get('WINDRES'):
    subprocess.run([os.environ['WINDRES'], '--target=pe-x86-64', 'kubiko.rc', '-O', 'coff', '-o', 'icon.o'],
                   cwd=ROOT / 'windows', check=True)

def rounded(x, y, w, h, r):
    return (f'M{x + r:.2f},{y:.2f}h{w - 2 * r:.2f}a{r:.2f},{r:.2f} 0 0 1 {r:.2f},{r:.2f}'
            f'v{h - 2 * r:.2f}a{r:.2f},{r:.2f} 0 0 1 {-r:.2f},{r:.2f}h{2 * r - w:.2f}'
            f'a{r:.2f},{r:.2f} 0 0 1 {-r:.2f},{-r:.2f}v{2 * r - h:.2f}a{r:.2f},{r:.2f} 0 0 1 {r:.2f},{-r:.2f}z')


paths = ''.join(
    f'    <path android:fillColor="{hexa(c)}" android:fillAlpha="{a}" android:pathData="{rounded(x, y, w, h, r)}" />\n'
    for x, y, w, h, r, c, a in fitted())
write('android/res/drawable/icon_foreground.xml',
      '<?xml version="1.0" encoding="utf-8"?>\n<vector xmlns:android="http://schemas.android.com/apk/res/android"\n'
      '    android:width="108dp" android:height="108dp"\n'
      '    android:viewportWidth="108" android:viewportHeight="108">\n' + paths + '</vector>\n')
write('android/res/drawable/icon_background.xml',
      '<?xml version="1.0" encoding="utf-8"?>\n<shape xmlns:android="http://schemas.android.com/apk/res/android">\n'
      f'    <gradient android:angle="270" android:startColor="{hexa(TOP)}" android:endColor="{hexa(BOTTOM)}" />\n</shape>\n')
