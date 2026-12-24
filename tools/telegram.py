"""Points the Telegram bot at the game: python tools/telegram.py https://address/of/the/page/
The bot's token comes from the KUBIKO_BOT_TOKEN variable and never belongs in this repository.
Needs Pillow. Without an address it only draws the avatar, target/avatar.jpg."""
import json, os, pathlib, sys, urllib.error, urllib.request
from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent
TEXTS = {  # the empty language is for everybody else
    '': ('A calm block puzzle you cannot lose. Every piece always fits, combos are big, nothing hurries you.\n\n'
         'Tap the button at the bottom left to play.',
         'A calm block puzzle you cannot lose'),
    'ru': ('Спокойная блок-головоломка, в которой нельзя проиграть. Каждой фигуре всегда есть место, '
           'комбо большие, никто не торопит.\n\nЧтобы играть, нажмите кнопку слева внизу.',
           'Спокойная блок-головоломка, в которой нельзя проиграть'),
}

# The Android icon without the margin that launchers cut off; Telegram makes it round.
layers = [Image.open(ROOT / f'android/res/drawable-nodpi/icon0_{n}.webp').convert('RGBA') for n in ('background', 'foreground')]
side = layers[0].width
avatar = Image.alpha_composite(layers[0], layers[1].resize(layers[0].size)).crop([round(side * k) for k in (1/8, 1/8, 7/8, 7/8)])
photo = ROOT / 'target/avatar.jpg'
avatar.convert('RGB').resize((640, 640), Image.LANCZOS).save(photo, quality=95)

def call(method, body, kind='application/json'):
    url = f'https://api.telegram.org/bot{os.environ["KUBIKO_BOT_TOKEN"]}/{method}'
    data = body if isinstance(body, bytes) else json.dumps(body).encode()
    try:
        answer = json.load(urllib.request.urlopen(urllib.request.Request(url, data, {'Content-Type': kind}), timeout=30))
    except urllib.error.HTTPError as e:
        answer = json.load(e)
    print(method, 'ok' if answer['ok'] else answer['description'])
    return answer['ok']

if len(sys.argv) > 1:
    page = sys.argv[1]
    assert page.startswith('https://')
    done = [call('setChatMenuButton', {'menu_button': {'type': 'web_app', 'text': 'Играть', 'web_app': {'url': page}}})]
    for code, (long, short) in TEXTS.items():
        done.append(call('setMyDescription', {'description': long, 'language_code': code}))
        done.append(call('setMyShortDescription', {'short_description': short, 'language_code': code}))
    edge = 'kubiko-avatar-edge'
    done.append(call('setMyProfilePhoto', b''.join([
        f'--{edge}\r\nContent-Disposition: form-data; name="photo"\r\n\r\n'.encode(),
        json.dumps({'type': 'static', 'photo': 'attach://avatar'}).encode(),
        f'\r\n--{edge}\r\nContent-Disposition: form-data; name="avatar"; filename="avatar.jpg"\r\nContent-Type: image/jpeg\r\n\r\n'.encode(),
        photo.read_bytes(), f'\r\n--{edge}--\r\n'.encode()]), f'multipart/form-data; boundary={edge}'))
    sys.exit(not all(done))
