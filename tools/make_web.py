"""Packs the game into one page that opens from disk: python tools/make_web.py
First: rustup target add wasm32-unknown-unknown
       cargo build --release --target wasm32-unknown-unknown
Needs Pillow. Writes dist/Kubiko.html."""
import base64, io, json, pathlib, re, subprocess
from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent
meta = json.loads(subprocess.check_output(
    ['cargo', 'metadata', '--format-version', '1', '--filter-platform', 'wasm32-unknown-unknown'], cwd=ROOT))
package = lambda name: next(p for p in meta['packages'] if p['name'] == name)
engine = pathlib.Path(package('macroquad')['manifest_path']).parent / 'js/mq_js_bundle.js'

def icon(theme):
    out = io.BytesIO()
    Image.frombytes('RGBA', (64, 64), (ROOT / f'assets/icon/{theme}/64.rgba').read_bytes()).save(out, 'PNG', optimize=True)
    return 'data:image/png;base64,' + base64.b64encode(out.getvalue()).decode()

themes = (ROOT / 'src/draw.rs').read_text(encoding='utf-8')
colors, bottoms = (['#' + c.lower() for c in re.findall(name + r': hex\(0x(\w{6})\)', themes)] for name in ('bg_top', 'bg_bottom'))
icons = [icon(i) for i in range(len(colors))]
code = engine.read_text(encoding='utf-8')
assert '</script' not in code
parts = {
    'VERSION': package('kubiko')['version'],
    'ICON': icons[0], 'ICONS': json.dumps(icons), 'COLORS': json.dumps(colors), 'BOTTOMS': json.dumps(bottoms),
    'ENGINE': code,
    'PROGRAM': base64.b64encode((ROOT / 'target/wasm32-unknown-unknown/release/kubiko.wasm').read_bytes()).decode(),
}
page = (ROOT / 'web/page.html').read_text(encoding='utf-8')
page = re.sub(r'\{\{(\w+)\}\}', lambda m: parts[m[1]], page)
out = ROOT / 'dist/Kubiko.html'
out.parent.mkdir(exist_ok=True)
out.write_text(page, encoding='utf-8', newline='\n')
print(out, len(page.encode()) // 1024, 'KB')
