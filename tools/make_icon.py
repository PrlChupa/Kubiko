"""Regenerates every icon from one description: python tools/make_icon.py
Needs Pillow. Set WINDRES=/path/to/llvm-windres to also rebuild the Windows
resource object."""
import io, math, os, pathlib, struct, subprocess
from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = pathlib.Path(__file__).resolve().parent.parent
# The game in one picture: a piece hovers over the very gap it fits.
# Blocks and colors are those of the Night theme in src/draw.rs; the start
# animation in src/splash.rs shows the same layout.
WELL, CELL = '#0E0C20', '#1C1837'
BLOCKS = {'v': '#8C85FF', 'c': '#4FC2FA'}
PIECE = '#FF6B82'
BOARD = ['vv.c', 'v..c', 'v.cc', 'vvcc']
GAP = [(2, 0), (1, 1), (2, 1), (1, 2)]
LIFT, SCALE = 0.36, 1.1  # how far off its place the piece hovers, and its size
UNIT = 256  # pixels per cell while drawing


def make_block(size=UNIT):
    """Shade and outline of a block: the formula of `tile_texture` in src/draw.rs."""
    def sdf(x, y, half, r):
        dx, dy = abs(x) - (half - r), abs(y) - (half - r)
        return math.hypot(max(dx, 0), max(dy, 0)) + min(max(dx, dy), 0) - r
    shade, shape = Image.new('L', (size, size)), Image.new('L', (size, size))
    for py in range(size):
        for px in range(size):
            x, y = ((p + 0.5) * 128 / size - 64 for p in (px, py))
            v = 0.74
            if sdf(x, y + 5, 54, 20) < 0:
                v = 0.93 - 0.05 * y / 64
            if max(sdf(x, y + 36, 40, 40), y + 26) < 0:
                v = 1
            if y > 50:
                v = 0.62
            shade.putpixel((px, py), int(v * 255))
            shape.putpixel((px, py), int(min(max(0.5 - sdf(x, y, 63, 26), 0), 1) * 255))
    return Image.merge('RGB', (shade,) * 3), shape


SHADE, SHAPE = make_block()


def put(image, x, y, size, color):
    """A block centered at (x, y), in cells."""
    block = ImageChops.multiply(SHADE, Image.new('RGB', SHADE.size, color))
    block.putalpha(SHAPE)
    px = round(size * UNIT)
    block = block.resize((px, px), Image.LANCZOS)
    image.alpha_composite(block, (round(x * UNIT - px / 2), round(y * UNIT - px / 2)))


def board(margin=0):
    """The board, optionally continued by whole cells beyond the picture."""
    n = 4 + 2 * margin
    image = Image.new('RGBA', (n * UNIT, n * UNIT), WELL)
    draw = ImageDraw.Draw(image)
    for y in range(n):
        for x in range(n):
            c = BOARD[min(max(y - margin, 0), 3)][min(max(x - margin, 0), 3)]
            if c == '.':
                edge = 0.03 * UNIT
                draw.rounded_rectangle([x * UNIT + edge, y * UNIT + edge, (x + 1) * UNIT - edge, (y + 1) * UNIT - edge],
                                       0.19 * UNIT, fill=CELL)
            else:
                put(image, x + 0.5, y + 0.5, 0.95, BLOCKS[c])
    return image


def piece(margin=0):
    """The hovering piece with its shadow on a transparent picture."""
    n = 4 + 2 * margin
    spots = [(margin + 2 + LIFT + (x - 1.5) * SCALE, margin + 1.5 + LIFT + (y - 1) * SCALE) for x, y in GAP]
    shadow = Image.new('L', (n * UNIT, n * UNIT))
    draw = ImageDraw.Draw(shadow)
    half = SCALE / 2 - 0.02
    for x, y in spots:
        draw.rounded_rectangle([(x - half) * UNIT, (y - half + 0.16) * UNIT, (x + half) * UNIT, (y + half + 0.12) * UNIT],
                               0.22 * UNIT, fill=235)
    image = Image.new('RGBA', shadow.size, WELL)
    image.putalpha(shadow.filter(ImageFilter.GaussianBlur(0.09 * UNIT)))
    for x, y in spots:
        put(image, x, y, 0.97 * SCALE, PIECE)
    return image


def desktop():
    image = board()
    image.alpha_composite(piece())
    corners = Image.new('L', image.size)
    ImageDraw.Draw(corners).rounded_rectangle([0, 0, image.width - 1, image.height - 1], 0.225 * image.width, fill=255)
    image.putalpha(corners)
    return image


ICON = desktop()


def render(n):
    return ICON.resize((n, n), Image.LANCZOS)


def encoded(image, kind, **options):
    data = io.BytesIO()
    image.save(data, kind, **options)
    return data.getvalue()


def ico(sizes):
    images = [encoded(render(n), 'PNG', optimize=True) for n in sizes]
    head, offset = struct.pack('<HHH', 0, 1, len(sizes)), 6 + 16 * len(sizes)
    for n, data in zip(sizes, images):
        head += struct.pack('<BBBBHHII', n % 256, n % 256, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
    return head + b''.join(images)


def write(path, data):
    path = ROOT / path
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data.encode() if isinstance(data, str) else data)


for n in (16, 32, 64):  # window and taskbar icon
    write(f'assets/icon/{n}.rgba', render(n).tobytes())
write('assets/icon/preview.png', encoded(render(256), 'PNG', optimize=True))
write('windows/kubiko.ico', ico([16, 24, 32, 48, 64, 128, 256]))
write('windows/kubiko.rc', '1 ICON "kubiko.ico"\n')
if os.environ.get('WINDRES'):
    subprocess.run([os.environ['WINDRES'], '--target=pe-x86-64', 'kubiko.rc', '-O', 'coff', '-o', 'icon.o'],
                   cwd=ROOT / 'windows', check=True)

# Android shows the middle 72 of 108 units, cut to the launcher's shape: with
# one extra cell on each side that is exactly the desktop picture.
for name, image in (('background', board(1).convert('RGB')), ('foreground', piece(1))):
    write(f'android/res/drawable-nodpi/icon_{name}.webp',
          encoded(image.resize((432, 432), Image.LANCZOS), 'WEBP', quality=92, method=6))
