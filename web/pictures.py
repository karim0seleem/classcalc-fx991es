"""Makes react/case*.webp and react/signs.webp from pictures taken by the desktop program (needs Pillow).

    classcalc-es --shot off.png --keys "shift ac" --scale 1.1
    classcalc-es --shot signs0.png --keys "shift ac" --scale 1.1 --signs 0      (and signs1.png with --signs 1)
    python pictures.py FOLDER_OF_THE_PICTURES
"""
import pathlib, sys
from PIL import Image

W = 773.0
SIGNS = (88, 79, 596, 25)  # left, top, width, height of the row of signs; the picture has two rows, for every other sign
src, out = pathlib.Path(sys.argv[1]), pathlib.Path(__file__).parent / 'react'

case = Image.open(src / 'off.png').convert('RGB')
u = case.width / W
assert abs(case.height - 1292 * u) < 2, 'the window did not fit on the screen: take the pictures with a smaller scale'
for name, w in (('case', case.width), ('case-small', 480)):
    im = case if case.width == w else case.resize((w, round(w * case.height / case.width)), Image.LANCZOS)
    im.save(out / f'{name}.webp', quality=90, method=6, use_sharp_yuv=True)

x, y, w, h = (round(v * u) for v in SIGNS)
grey = lambda f: Image.open(src / f).convert('L').crop((x, y, x + w, y + h)).tobytes()
blank = grey('off.png')
ink = b''.join(bytes(max(0, min(255, round(255 * (b - f) / (b - 12)))) for b, f in zip(blank, grey(f'signs{k}.png'))) for k in (0, 1))
s = Image.new('RGBA', (w, h * 2), (12, 12, 12, 0))
s.putalpha(Image.frombytes('L', s.size, ink))
s.save(out / 'signs.webp', lossless=True, method=6)
