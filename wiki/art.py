"""Makes the fonts and backgrounds of the wiki from the art of the game. usage: python art.py   (after build/menuart.py)
funkin.woff = the hand-drawn letters, vcr.woff = VCR OSD Mono, paper.webp and paper-dark.webp = the pencil drawing"""
import json, os, re
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.t2CharStringPen import T2CharStringPen
from fontTools.svgLib.path import parse_path
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from PIL import Image
H = os.path.dirname(os.path.abspath(__file__)); G = H + '/../assets/out/'; O = H + '/assets/'; U = .375; K = 10     # 10 font units per pixel of the game: a capital letter is 700 high
L = json.load(open(G + 'menu.json', encoding='utf8'))['letters']; order, cmap, glyphs, adv = ['.notdef', 'space'], {32: 'space'}, {}, {'.notdef': (400, 0), 'space': (280, 0)}
for n in order: glyphs[n] = T2CharStringPen(adv[n][0], None).getCharString()
for c in range(33, 127):
    r = L['d1:' + chr(c)]; svg = open(G + r['file'], encoding='utf8').read(); d = re.findall(r' d="([^"]+)"', svg)[1]; px, py = map(float, re.search(r'translate\(([-\d.]+) ([-\d.]+)\)', svg).groups()); n = f'c{c}'; w = round(r['advance'] / U * K); p = T2CharStringPen(w, None)
    parse_path(d, TransformPen(p, (K, 0, 0, -K, w / 2 + (px - r['cx'] / U) * K, 350 - (py - r['cy'] / U) * K))); glyphs[n] = p.getCharString(); order.append(n); cmap[c] = n; adv[n] = (w, 0)
f = FontBuilder(1000, isTTF=False); f.setupGlyphOrder(order); f.setupCharacterMap(cmap); f.setupCFF('WhiskerLetters', {}, glyphs, {}); f.setupHorizontalMetrics(adv); f.setupHorizontalHeader(ascent=900, descent=-200)
f.setupNameTable(dict(familyName='Whisker Letters', styleName='Regular', copyright="Letters by The Funkin' Crew")); f.setupOS2(sTypoAscender=900, sTypoDescender=-200, usWinAscent=900, usWinDescent=200); f.setupPost(); f.font.flavor = 'woff'; f.save(O + 'funkin.woff')
v = TTFont(G + '../fonts/vcr.ttf'); v.flavor = 'woff'; v.save(O + 'vcr.woff')
a = Image.open(G + 'Menu/paper.png').convert('RGB').convert('HSV'); h, s, w = a.split(); h = h.point(lambda x: (x + 36) % 256); Image.merge('HSV', (h, s, w)).convert('RGB').save(O + 'paper.webp', quality=70, method=6)
Image.open(G + 'Menu/paper dark.png').convert('RGB').save(O + 'paper-dark.webp', quality=70, method=6)
for x in ('funkin.woff', 'vcr.woff', 'paper.webp', 'paper-dark.webp'): print(x, os.path.getsize(O + x) // 1000, 'KB')
