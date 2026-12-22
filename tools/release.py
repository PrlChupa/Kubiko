"""Describes a release for the in-game updater: python tools/release.py
Run after both builds. Writes update.txt and notes.md next to the files in
target/release-assets; publish update.txt with every release."""
import hashlib, pathlib, re

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / 'target/release-assets'
version = re.search(r'^version = "(.+)"', (ROOT / 'Cargo.toml').read_text(encoding='utf-8'), re.M)[1]
assert f'versionName="{version}"' in (ROOT / 'android/AndroidManifest.xml').read_text(encoding='utf-8')
log = (ROOT / 'CHANGELOG.md').read_text(encoding='utf-8')
section = next(s for s in log.split('\n## ')[1:] if s.split('\n')[0].strip() == version)
notes = [line for line in section.split('\n') if line.startswith('- ')]
assert notes and all(' / ' in n for n in notes)
files = []
for name in ('Kubiko.exe', 'Kubiko.apk'):
    data = (OUT / name).read_bytes()
    files.append(f'{name} {len(data)} {hashlib.sha256(data).hexdigest()}')
(OUT / 'update.txt').write_text('\n'.join([f'version {version}', *files, *notes]) + '\n', encoding='utf-8', newline='\n')
(OUT / 'notes.md').write_text('\n'.join(notes) + '''

**Windows:** Kubiko.exe · **Android 8+:** Kubiko.apk (подписан отладочным ключом / debug-signed)
''', encoding='utf-8', newline='\n')
print((OUT / 'update.txt').read_text(encoding='utf-8'))
