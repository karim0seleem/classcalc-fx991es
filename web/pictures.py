"""Makes react/case*.webp and react/signs.webp from pictures taken by the desktop program (needs Pillow).

    classcalc-es --alone --shot off0.66.png --keys "shift ac" --scale 0.66
    classcalc-es --alone --shot off1.png --keys "shift ac" --scale 1.0975
    classcalc-es --alone --shot signs0.png --keys "shift ac" --scale 1.0975 --signs 0      (and signs1.png with --signs 1)
    python pictures.py FOLDER_OF_THE_PICTURES
"""
import math, pathlib, sys
from PIL import Image, ImageDraw

W, H = 630.0, 1312.0
SIGNS = (476, 218, 498, 24)  # left, top, width, height of the row of signs; the picture has two rows, for every other sign
src, out = pathlib.Path(sys.argv[1]), pathlib.Path(__file__).parent / 'react'


def body(inset):
    """The edge of the case: `body` in app/src/skin.rs"""
    cx, cy, w, h, r = 709 - 394, 709.8 - 54, 308.5 - inset, 649.3 - inset, 92 - inset * .8
    for i in range(720):
        a = (i + .5) * math.tau / 720
        c, s = math.cos(a), math.sin(a)
        q = lambda v: abs(v) ** (2 / 2.35) * r
        yield cx + math.copysign(w - r + q(c), c), cy + math.copysign(h - r + q(s), s)


for scale, name in (('0.66', 'case-small'), ('1', 'case')):
    im = Image.open(src / f'off{scale}.png').convert('RGB')
    u = min(im.width / W, im.height / H)
    k = 8
    edge = Image.new('L', (im.width * k, im.height * k))
    ox, oy = (im.width - W * u) / 2, (im.height - H * u) / 2
    ImageDraw.Draw(edge).polygon([((x * u + ox) * k, (y * u + oy) * k) for x, y in body(.8)], fill=255)
    im.putalpha(edge.resize(im.size, Image.BOX))
    # nothing is left of the background it stood on
    clear = Image.new('RGBA', im.size, (9, 9, 9, 0))
    clear.paste(im, mask=im.getchannel('A').point(lambda a: 255 if a else 0))
    clear.save(out / f'{name}.webp', quality=82, alpha_quality=90, method=6)

    if name == 'case':
        x, y, w, h = SIGNS
        n = round(w * u), round(h * u)
        left, top = round((x - 394) * u + ox), round(y * u + oy)
        grey = lambda f: Image.open(src / f).convert('L').crop((left, top, left + n[0], top + n[1])).tobytes()
        blank = grey(f'off{scale}.png')
        ink = b''.join(bytes(max(0, min(255, round(255 * (b - f) / (b - 18)))) for b, f in zip(blank, grey(f'signs{k}.png'))) for k in (0, 1))
        s = Image.new('RGBA', (n[0], n[1] * 2), (0x12, 0x12, 0x14, 0))
        s.putalpha(Image.frombytes('L', s.size, ink))
        s.save(out / 'signs.webp', lossless=True, method=6)
