"""The stickers on the cards and tiles, put together from the notes, icons and poses of the game. usage: python pics.py   (needs Edge or Chrome for the white edges)
Output: assets/out/Menu/pic_* and assets/out/pics.json. build.py only needs that output."""
import json, math, os, re, io, sys
import numpy as np
from PIL import Image
from scipy import ndimage as nd
from playwright.sync_api import sync_playwright
from trace import outline
import ink
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); O = ROOT + '/assets/out/'; C = json.load(open(O + 'costumes.json', encoding='utf8'))['costumes']; g = lambda v: ('%.3f' % v).rstrip('0').rstrip('.')
find = lambda s, name: next(c for c in C[s] if c['name'] in (name, name + ' 1'))


def one(s, name, x, y, size=1.0, turn=0, op=1, flip=False):
    """A costume of the game with its centre at x, y"""
    c = find(s, name); b = re.sub(r'^<svg[^>]*>|</svg>\s*$', '', open(O + c['file'], encoding='utf8').read().strip())
    return f'<g transform="translate({g(x)} {g(y)}) rotate({g(turn)}) scale({g(-size if flip else size)} {g(size)}) translate({g(-c["cx"])} {g(-c["cy"])})"' + (f' opacity="{op}"' if op < 1 else '') + f'>{b}</g>'


note = lambda d, x, y, size=.5, turn=0, op=1: one('Notes', f'note {d}', x, y, size, turn, op)
PICS = {}
def pic(name, w, h, body, edge=2.6): PICS[name] = (w, h, body, edge)


# ---- the cards. The body of the card is about 110 wide, the picture may stick out a little.
pic('pic story', 132, 124, one('gf', 'cheer 3', 66, 63, .345))
pic('pic freeplay', 132, 124, one('bf', 'hey 3', 64, 62, .5))
pic('pic marathon', 132, 124, one('gf', 'icon 1', 96, 30, .62, 8) + one('bf', 'icon 1', 38, 50, .74, -8) + one('dad', 'icon 1', 78, 80, 1.02, 4), 3)
R4 = [('up', 0, -1), ('right', 1, 0), ('down', 0, 1), ('left', -1, 0)]
pic('pic endless', 132, 124, ''.join(note({'up': 'right', 'right': 'down', 'down': 'left', 'left': 'up'}[d], 66 + 31 * x, 62 + 31 * y, .78) for d, x, y in R4), 3)
pic('pic survival', 132, 132, one('bf', 'firstDeath 9', 70, 68, .43))
pic('pic modifiers', 132, 124, note('left', 30, 74, .62, -28) + note('up', 92, 32, .5, 24) + note('right', 104, 84, .82, 18) + note('down', 58, 46, .95, -14), 3)
pic('pic characters', 132, 132, one('dad', 'singLEFT 2', 66, 68, .315))
def grid():
    b = ink.fill(ink.shape([(22, 10), (110, 10), (110, 114), (22, 114)], 4, .6, 2), '#000')
    for i in range(4):
        for j in range(5): b += f'<rect x="{26 + i * 20}" y="{12.5 + j * 20}" width="20" height="20" fill="{("#fff", "#d9d5d5")[(i + j) % 2]}"/>'
    return b
pic('pic charts', 132, 124, grid() + note('left', 36, 34, .34) + note('up', 76, 34, .34) + note('down', 56, 63, .34) + note('right', 96, 84, .34) + note('left', 36, 96, .34))
# the stage: the curtains with a light, the modchart: notes on a wave, the weeks: the title pictures as posters, the songs: a record
def stage():
    a = lambda n, x, y, k: one('mainStage', n, x, y, k); return f'<clipPath id="s"><path d="{ink.shape([(8, 14), (124, 10), (122, 106), (10, 110)], 8, .8, 2)}"/></clipPath>' + ink.fill(ink.shape([(5, 11), (127, 7), (125, 109), (7, 113)], 7, 1, 2), '#000') + '<g clip-path="url(#s)">' + a('stageBack', 66, 52, .2) + a('stageFront', 66, 96, .2) + a('stageCurtains', 66, 46, .2) + '</g>' + one('bf', 'idle 1', 92, 84, .22) + one('dad', 'idle 1', 38, 74, .2)
pic('pic stages', 132, 124, stage(), 3)
pic('pic modcharts', 132, 124, ''.join(note(d, 24 + 28 * i, 62 + 26 * math.sin(i * 1.7 + .4), .62, 24 * math.cos(i * 1.7 + .4)) for i, d in enumerate(('left', 'down', 'up', 'right'))) + ink.stroke(8, 106, 124, 104, 3.2, '#111', 5) + ''.join(ink.fill(ink.shape([(x, 98), (x + 7, 105), (x, 112), (x - 7, 105)], x, .4, 1.4), c) for x, c in ((30, '#f9393f'), (62, '#12fa05'), (102, '#00ffff'))), 3)
def poster(x, y, w, h, turn, body, k): return f'<g transform="translate({x} {y}) rotate({turn})">' + ink.fill(ink.shape([(-w / 2 - 3, -h / 2 - 3), (w / 2 + 3, -h / 2 - 3), (w / 2 + 3, h / 2 + 3), (-w / 2 - 3, h / 2 + 3)], k, 1, 3), '#000') + ink.fill(ink.shape([(-w / 2, -h / 2), (w / 2, -h / 2), (w / 2, h / 2), (-w / 2, h / 2)], k + 1, 1, 3), '#f9cf51') + body + '</g>'
pic('pic weeks', 132, 124, poster(46, 54, 58, 78, -9, one('gf', 'cheer 1', 0, 4, .2), 21) + poster(88, 68, 58, 78, 7, one('dad', 'idle 1', 0, 5, .17), 31), 3)
def disc():
    R = lambda r, k, a=.8: ink.round_shape(66, 60, r, k, a, 22); b = ink.fill(R(50, 1), '#000') + ink.fill(R(46, 2), '#2b2b2b')
    for r, k in ((40, 3), (34, 4), (28, 5)): b += f'<path fill-rule="evenodd" d="{R(r, k)}{R(r - 1.3, k + 20)}"/>'
    return b + ink.fill(R(20, 6), '#000') + ink.fill(R(17, 7), '#f9393f') + ink.fill(R(3, 8, .3), '#000')
pic('pic songs', 132, 124, disc() + note('up', 34, 30, .5, -18) + note('right', 100, 92, .5, 14), 3)
# ---- the buttons of the main menu, about 36 x 34
box_ = json.load(open(O + 'menu.json', encoding='utf8'))['costumes']; C['Menu'] = box_
pic('icon play', 48, 40, one('bf', 'icon 1', 24, 20, .4), 2)
pic('icon options', 48, 44, one('Menu', 'check on', 23, 23, .68), 2)
pic('icon credits', 48, 40, one('gf', 'icon 1', 24, 20, .46), 2)
# ---- the tiles of the modifiers, about 60 x 34
fast = ''.join(ink.stroke(2 + a, y, 27 + a, y - .5, 3, '#111', i) for i, (a, y) in enumerate(((4, 11), (-2, 18), (5, 25))))
pic('mod rate', 68, 36, fast + note('right', 46, 18, .56), 2)
pic('mod side', 64, 36, one('dad', 'icon 1', 45, 18, .36) + one('bf', 'icon 1', 19, 18, .36), 2)
pic('mod mirror', 64, 36, note('left', 18, 18, .5) + ink.stroke(32, 4, 32, 32, 2.6, '#111', 3) + note('right', 46, 18, .5), 2)
pic('mod shuffle', 68, 38, note('right', 13, 20, .42, -16) + note('up', 27, 14, .42, 20) + note('left', 40, 21, .42, 24) + note('down', 53, 15, .42, -12), 2)
pic('mod hidden', 64, 36, note('up', 14, 18, .44, 0, .22) + note('up', 32, 18, .44, 0, .5) + note('up', 50, 18, .44), 0)
pic('mod drunk', 68, 40, note('left', 12, 21, .4, -14) + note('down', 26, 14, .4, 10) + note('up', 40, 21, .4, -10) + note('right', 53, 14, .4, 14), 2)
pic('mod tornado', 68, 48, note('left', 20, 18, .5, 30) + note('up', 45, 16, .42, 80) + note('right', 43, 31, .32, 150) + note('down', 30, 36, .22, 220), 2)
pic('mod mini', 64, 36, one('Strums', 'static up', 26, 18, .58) + note('up', 50, 26, .24), 2)
pic('mod drain', 64, 36, one('bf', 'icon 2', 32, 18, .42), 2)
pic('mod sudden', 70, 60, one('bf', 'firstDeath 9', 36, 30, .19), 1.6)
pic('mod practice', 64, 36, one('gf', 'icon 1', 32, 18, .44), 2)
pic('mod botplay', 64, 36, one('Strums', 'confirm left 3', 18, 18, .36) + one('Strums', 'confirm right 3', 46, 18, .36), 0)

if __name__ == '__main__':
    K = 4; rows = []
    with sync_playwright() as p:
        b = p.chromium.launch(channel=os.environ.get('CHANNEL', 'msedge')); page = b.new_page(viewport=dict(width=600, height=600)); jobs = []
        for name, (w, h, body, edge) in PICS.items():
            page.set_content(f'<style>body{{margin:0}}svg{{display:block}}</style><svg xmlns="http://www.w3.org/2000/svg" width="{w * K}" height="{h * K}" viewBox="0 0 {w} {h}">{body}</svg>')
            im = Image.open(io.BytesIO(page.screenshot(omit_background=True, clip=dict(x=0, y=0, width=w * K, height=h * K)))); a = np.asarray(im.convert('RGBA'))[..., 3] / 255; out = body
            if edge:                                                                        # a white edge around everything, like a sticker
                d = nd.distance_transform_edt(a < .5); f = nd.gaussian_filter(np.clip(edge * K - d + .5, 0, 1), 2); out = f'<g transform="scale({1 / K:g})"><path fill="#fff" d="{outline(f, tol=1.2)}"/></g>' + body
            y, x = np.nonzero(a > .1); pad = edge + 1.5; x0, x1, y0, y1 = max(0, x.min() / K - pad), min(w, x.max() / K + pad), max(0, y.min() / K - pad), min(h, y.max() / K + pad)
            if x.min() == 0 or y.min() == 0 or x.max() == w * K - 1 or y.max() == h * K - 1: print('touches the edge:', name)
            fn = 'Menu/' + name.replace(' ', '_') + '.svg'; svg = f'<svg xmlns="http://www.w3.org/2000/svg" width="{g(x1 - x0)}" height="{g(y1 - y0)}" viewBox="0 0 {g(x1 - x0)} {g(y1 - y0)}"><g transform="translate({g(-x0)} {g(-y0)})">{out}</g></svg>'
            open(O + fn, 'w', encoding='utf8', newline='').write(svg); rows.append(dict(name=name, file=fn, cx=round((x1 - x0) / 2, 2), cy=round((y1 - y0) / 2, 2))); jobs.append(len(svg) // 1000)
        b.close()
    json.dump(rows, open(O + 'pics.json', 'w', encoding='utf8'), indent=0); print(len(rows), 'pictures', sum(jobs), 'KB', dict(zip(PICS, jobs)))
