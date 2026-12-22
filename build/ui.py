"""The shapes of the menus: cards, plates, strips, bars and the pictures for the editors. The art of the base game comes from menuart.py, the stickers from pics.py.
Every entry is (name, svg, centre x, centre y). One svg unit is one Scratch unit at size 100."""
import json, math, os, random, re
from fonts import body, ROOT
from ink import *
ART = json.load(open(ROOT + '/assets/out/menu.json', encoding='utf8')); PICS = json.load(open(ROOT + '/assets/out/pics.json', encoding='utf8'))


def doc(w, h, body, cx=None, cy=None, defs=''):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w:g}" height="{h:g}" viewBox="0 0 {w:g} {h:g}">{"<defs>" + defs + "</defs>" if defs else ""}{body}</svg>',
            w / 2 if cx is None else cx, h / 2 if cy is None else cy)


def box(w, h, op=.6, col='#000'): return f'<rect width="{w:g}" height="{h:g}" fill="{col}"' + (f' fill-opacity="{op}"' if op < 1 else '') + '/>'


def txt(s, x, y, size, col, align='left'): return f'<g fill="{col}">{body.line(s, x, y, size, align)[0]}</g>'


def drawing(r): return r['name'], open(f"{ROOT}/assets/out/{r['file']}", encoding='utf8').read(), r['cx'], r['cy']


def art(*starts): return [drawing(r) for r in ART['costumes'] if r['name'].startswith(starts) and 'bitmap' not in r]


def bold(s, x, y, size=1.0, align='left'):
    """A line in the hand-drawn letters, for pictures that contain fixed text. y is the middle of the letters."""
    L = [None if c == ' ' else ART['letters']['b1:' + c] for c in s]; adv = [10.5 if l is None else l['advance'] for l in L]; w = sum(adv) * size; x -= {'left': 0, 'center': w / 2, 'right': w}[align]; out = ''
    for l, a in zip(L, adv):
        if l: out += f'<g transform="translate({x + (a / 2 - l["cx"]) * size:.2f} {y - l["cy"] * size:.2f}) scale({size:g})">' + re.sub(r'</?svg[^>]*>', '', drawing(l)[1]) + '</g>'
        x += a * size
    return out


FLASH = (('black', '#000'), ('white', '#fff'), ('red', '#ff2828'), ('blue', '#286eff'), ('green', '#3cdc5a'), ('yellow', '#ffdc3c'), ('purple', '#a03ce6'), ('pink', '#ff5ab4'))
PIECES = (1, 2, 4, 8, 16, 32, 64, 128)


def paint():
    o = [('size helper', *doc(120, 90, ''))] + art('menu play', 'menu options', 'menu credits', 'enter ', 'arrow', 'check ', 'level ', 'tracks')
    o.append(('dark', *doc(480, 360, box(480, 360, 1))))
    o.append(('time bar', *doc(154, 8, box(154, 8, 1))))
    for w in PIECES: o.append((f'time {w}', *doc(w, 5, box(w, 5, 1, '#fff'), 0, 2.5)))
    return o + menu_shapes() + [drawing(r) for r in PICS]


# ------------------------------------------------------------------ everything you choose in the menus, drawn with ink.py
def triple(o, name, w, h, draw, cx=None, cy=None):
    """Three drawings of the same thing. The chosen one of a menu shows them in turn, so it wobbles like the letters."""
    for i in (1, 2, 3): o.append((f'{name} {i}', *doc(w, h, draw(i * 7), cx, cy)))


def strips(o):
    """The black strips at the top and the bottom, with one colored brush stroke along the edge."""
    a, c = rough_line(0, 560, 36, 30, 1, 1.1), rough_line(0, 560, 41, 34.5, 3, 1.1)
    o.append(('strip top', *doc(560, 60, band([(0, 0), (560, 0)], c, RED) + band([(0, 0), (560, 0)], a, INK), 280, 0)))
    a, c = rough_line(0, 560, 23, 13, 5, 1.1), rough_line(0, 560, 18.5, 9.5, 6, 1.1); o.append(('strip bottom', *doc(560, 50, band(c, [(0, 50), (560, 50)], RED) + band(a, [(0, 50), (560, 50)], INK), 280, 50)))


def menu_shapes():
    o = []; strips(o); box = lambda x, y, w, h, s, col, seed, line=4, r=4: inked(lean(x, y, w, h, s), col, seed, line, .9, r)
    # the plates of the main menu
    o.append(('button', *doc(236, 46, box(6, 5, 212, 34, 11, '#2b2b2b', 11), 0, 22)))
    triple(o, 'button on', 246, 52, lambda k: box(6, 5, 222, 40, 13, RED, k, 5) + stroke(20, 39.5, 214, 38, 3.4, DEEP, k + 1) + stroke(178, 11, 226, 10, 3, '#fff', k + 2, 0, .75), 0, 25)
    # the cards
    def card(k, on):
        col, low = (RED, DEEP) if on else ('#8f2f3a', '#6b1f2b')
        b = box(7, 6, 112, 174, 14, col, k, 5.5, 7) + hatch(94, 66, 20, 52, low, k, 5.5, 1.8, 1, .3) + hatch(20, 14, 34, 22, low, k + 9, 6, 1.5, 1, .9)
        return b + fill(shape([(14.6, 132), (119, 124), (115.5, 177), (10.5, 177)], k + 3, 1.3, 4), INK)
    o.append(('card', *doc(140, 188, card(21, 0), 69, 93))); triple(o, 'card on', 140, 188, lambda k: card(k, 1), 69, 93)
    # song plates, tabs and the row in the options
    o.append(('capsule', *doc(268, 42, box(5, 5, 244, 30, 9, '#2b2b2b', 31), 131, 20)))
    triple(o, 'capsule on', 268, 42, lambda k: box(5, 5, 244, 30, 9, RED, k + 30, 4.5) + hatch(196, 9, 46, 21, DEEP, k, 6, 1.6, 1, .5), 131, 20)
    o.append(('tab', *doc(132, 38, box(4, 4, 114, 28, 8, '#2b2b2b', 41), 65, 18))); triple(o, 'tab on', 132, 38, lambda k: box(4, 4, 114, 28, 8, RED, k + 40, 4.5) + stroke(16, 28, 112, 27, 2.6, DEEP, k), 65, 18)
    o.append(('row on', *doc(330, 24, fill(shape(lean(3, 2, 318, 19, 5), 5, 1, 3), RED, .85), 165, 12)))
    # the tiles of the modifiers
    foot = lambda k: fill(shape([(8.5, 39.5), (103.5, 38), (101, 53), (6, 53)], k, .7, 3), INK)
    o.append(('tile', *doc(114, 64, box(5, 5, 96, 48, 7, '#3a3a3a', 51) + foot(52), 56.5, 29))); triple(o, 'tile on', 114, 64, lambda k: box(5, 5, 96, 48, 7, RED, k + 50, 4.5) + hatch(82, 8, 16, 22, DEEP, k, 5.5, 1.6, 1, .3) + foot(k + 52), 56.5, 29)
    p = lean(5, 5, 102, 54, 7); d = lambda a, k: shape(grow(p, a), k, .8, 5)
    triple(o, 'tile edge', 120, 68, lambda k: f'<path fill-rule="evenodd" d="{d(3.4, k)}{d(-1.2, k + 1)}"/><path fill="#fff" fill-rule="evenodd" d="{d(2, k + 2)}{d(-.2, k + 3)}"/>', 59.5, 32)
    # panels: options, results, pause
    o.append(('panel wide', *doc(336, 192, box(8, 6, 306, 174, 14, '#141414', 61, 6, 7) + stroke(17, 176, 28, 12, 6.5, RED, 62), 168, 93)))
    a = [(x, y) for y, x in rough_line(0, 380, 246, 192, 63, 1.6)]; b = [(x, y) for y, x in rough_line(0, 380, 239, 187, 64, 1.2)]
    side = lambda p, c: fill('M0 0' + f'L{p[0][0]:.1f} {p[0][1]:.1f}' + smooth(p) + 'L0 380Z', c)
    o.append(('side', *doc(252, 380, side(a, RED) + side(b, INK), 0, 190)))
    # small things
    o.append(('slider', *doc(94, 10, stroke(0, 5, 94, 5, 7, '#000', 71) + stroke(2, 5, 92, 5, 3.4, '#8a8a8a', 72))))
    o.append(('knob', *doc(18, 18, fill(round_shape(9, 9, 7.6, 73, .7, 8), INK) + fill(round_shape(9, 9, 5.2, 74, .6, 8), '#fff'))))
    o.append(('pointer', *doc(26, 32, inked([(5, 4), (21, 16), (5, 28)], RED, 75, 5, .7, 2), 11, 16)))
    o.append(('badge', *doc(30, 30, fill(round_shape(15, 15, 13, 76, 1, 12), INK) + fill(round_shape(15, 15, 10, 77, .8, 12), RED))))
    o.append(('ring', *doc(90, 90, f'<path fill="#fff" fill-rule="evenodd" d="{round_shape(45, 45, 40, 78, 1.6, 20)}{round_shape(45, 45, 34, 79, 1.8, 20)}"/>')))
    o.append(('scrap', *doc(12, 9, fill(shape([(1.5, 1), (10.5, 2), (10, 8), (1, 7)], 80, .5, .6, 5), RED))))
    return o


def record():
    """The record behind the character in Freeplay."""
    R = lambda r, k, a=1.2: round_shape(80, 80, r, k, a, 26); b = fill(R(77, 1, 1.4), INK) + fill(R(72, 2), '#2b2b2b')
    for r, k in ((64, 3), (56, 4), (47, 5)): b += f'<path fill-rule="evenodd" d="{R(r, k)}{R(r - 1.5, k + 20)}"/>'
    b += ''.join(stroke(80 + 40 * math.cos(a), 80 + 40 * math.sin(a), 80 + 68 * math.cos(a), 80 + 68 * math.sin(a), 3, '#6a6a6a', i + 9) for i, a in enumerate((-1.95, -1.8, -1.62, 1.2, 1.36, 1.55)))
    return ('disc', *doc(160, 160, b + fill(R(33, 6), INK) + fill(R(29, 7), RED) + stroke(62, 72, 96, 66, 3.4, DEEP, 8) + stroke(63, 90, 92, 94, 3.4, DEEP, 9) + fill(round_shape(80, 80, 5, 10, .5, 6), INK)))


def backdrop(): return [('size helper', *doc(120, 90, ''))] + art('band') + [record(), ('splat', *doc(240, 240, splat(120, 120, 100, 8, DEEP, 15)))]


def overlay():
    o = [('size helper', *doc(120, 90, ''))]
    # the three strokes of paint that sweep over the screen when it changes, with dry ends on both sides
    for n, c, k in (('wipe color', RED, 1), ('wipe light', '#fff', 2), ('wipe ink', INK, 3)):
        b = fill(shape([(78, -4), (352, -4), (306, 188), (32, 188)], k, 2.2, 2, 30), c); r = random.Random(k)
        for side in (0, 1):
            y = -4
            while y < 184:                                       # every hair of the brush ends somewhere else
                h = r.uniform(7, 21); l = r.uniform(4, 34); x = 46 * (1 - (y + h / 2) / 184) + (32 if side == 0 else 306); a, e = (x - l, x + 20) if side == 0 else (x - 20, x + l)
                b += fill(shape([(a, y), (e, y + r.uniform(-2, 2)), (e, y + h), (a, y + h)], r.randrange(9999), 1.1, 5, 9), c); y += h + r.choice((-.5, -.5, 1.6))
        o.append((n, *doc(384, 184, b)))
    o.append(record())
    for n, c in FLASH: o.append((n, *doc(480, 360, box(480, 360, 1, c))))
    o.append(('letterbox', *doc(480, 360, '<path d="M0 0H480V45H0ZM0 315H480V360H0Z" fill="#000"/>')))
    return o


def health():
    o = [('size helper', *doc(120, 90, '')), ('frame', *doc(234, 12, '<path fill-rule="evenodd" d="M0 0H234V12H0ZM2 2V10H232V2Z"/>'))]
    for v in (2, 4, 6, 8, 10):
        for w in PIECES: o.append((f'bar {v} {w}', *doc(w, 8.6, f'<rect width="{w}" height="8.6" fill="rgb({round(25.5 * v)},0,0)"/>', 0, 4.3)))
    return o


def stage_light():
    """A cone of light. Its centre is the lamp, so it can swing."""
    return ('light', *doc(260, 330, '<path d="M118 0H142L260 330H0Z" fill="url(#a)"/>', 130, 0, '<linearGradient id="a" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ff6a5a" stop-opacity="0.85"/><stop offset="0.7" stop-color="#ff6a5a" stop-opacity="0.22"/><stop offset="1" stop-color="#ff6a5a" stop-opacity="0"/></linearGradient>'))


def lanes(): return [('strip', *doc(180, 360, box(180, 360, 1)))]


def song_card(): return [('song card', *doc(200, 34, box(200, 34), 0, 17))]


def words(lines, w, h, gap):
    """A picture of fixed text on a black box: pairs of (key, what it does). A key of None is a headline."""
    b = box(w, h); y = 13
    for k, t in lines:
        if k is None: b += txt(t, 6, y + 1, .42, '#fff'); y += 12; continue
        b += txt(k, 6, y, .36, '#ffd21f') + txt(t, gap, y, .36, '#fff'); y += 10.5
    return doc(w, h, b, 0, 0)


def chart_editor():
    o = [('size helper', *doc(120, 90, ''))]; b = '<rect x="-2" y="-7" width="212" height="324"/>'
    for i in range(8):
        for j in range(16): b += f'<rect x="{i * 26}" y="{j * 20 - 5}" width="26" height="20" fill="{("#e7e6e6", "#d9d5d5")[(i + j) % 2]}"/>'
    o.append(('grid', *doc(212, 324, f'<g transform="translate(2 7)">{b}<rect x="103" y="-5" width="2" height="320"/></g>', 106, 162)))
    o.append(('line', *doc(208, 1.6, box(208, 1.6, 1)))); o.append(('playhead', *doc(228, 3, box(228, 3, 1, '#ff2d2d'))))
    o.append(('help', *words([(None, 'Mouse'), ('click', 'add, remove'), ('drag', 'long note'), (None, 'Keys'), ('arrows', 'scroll'), ('space', 'play'), ('Q E', 'length'), ('V B', 'event +/-'), ('G', 'difficulty'), ('N', 'next song'), ('enter', 'test it'), ('X', 'save, leave')], 112, 138, 46)))
    return o


def character_editor():
    o = [('size helper', *doc(120, 90, '')), ('cross', *doc(24, 24, '<path d="M12 1V23M1 12H23" stroke="#000" stroke-width="5"/><path d="M12 2V22M2 12H22" stroke="#ff3b3b" stroke-width="2.2"/>')), ('floor', *doc(330, 200, '<path d="M0 100H330M165 0V200" stroke="#fff" stroke-width="1"/>'))]
    o.append(('help', *words([('W S', 'animation'), ('arrows', 'move, or drag'), ('O', 'what to move'), ('T', 'step'), ('N M', 'speed'), ('L', 'loop'), ('1 2', 'size'), ('3 4', 'zoom'), ('space', 'play again'), ('R', 'back to 0'), ('Q E', 'other character'), ('enter', 'save'), ('X', 'save, leave')], 128, 146, 42)))
    o.append(('side', *doc(172, 370, box(172, 370), 0, 185))); return o


def corner(i):
    """One corner of the screen, for the stage editor: 1 = top left, 2 = top right, 3 = bottom right, 4 = bottom left"""
    d = ('M2 22V2H22', 'M2 2H22V22', 'M22 2V22H2', 'M2 2V22H22')[i - 1]; x, y = ((2, 2), (22, 2), (22, 22), (2, 22))[i - 1]
    return (f'corner {i}', *doc(24, 24, f'<path d="{d}" stroke="#000" stroke-width="4.5" fill="none"/><path d="{d}" stroke="#ffd21f" stroke-width="2.2" fill="none"/>', x, y))


def labels(names, w, gap=12):
    """The names of some values below each other"""
    return doc(w, gap * len(names), ''.join(txt(n, 6, 8.5 + gap * i, .38, '#fff') for i, n in enumerate(names)), 0, 0)


def stage_editor():
    o = [('size helper', *doc(120, 90, '')), next(c for c in character_editor() if c[0] == 'cross'), ('panel', *doc(130, 370, box(130, 370, .75), 0, 185))] + [corner(i) for i in (1, 2, 3, 4)]
    for i, n in enumerate((('place', 'camera'), ('zoom',), ('place', 'size', 'scroll', 'layer', 'swing', 'pulse', 'color', 'picture'))): o.append((f'values {i + 1}', *labels(n, 90)))
    o.append(('help', *words([('W S', 'choose'), ('A D', 'which value'), ('arrows', 'change, or drag'), ('T', 'step'), ('V', 'add a picture'), ('C B', 'copy, delete'), ('U J', 'back, front'), ('3 4', 'zoom'), ('space', 'like in a song'), ('Q E', 'other stage'), ('H', 'hide the keys'), ('enter', 'save'), ('X', 'save, leave')], 128, 143, 44)))
    return o


def modchart_editor():
    o = [('size helper', *doc(120, 90, '')), ('timeline', *doc(480, 140, box(480, 140, .75), 240, 0)), ('playhead', *doc(3, 140, box(3, 140, 1, '#ff2d2d'), 1.5, 0))]
    o.append(('beats', *doc(642, 140, ''.join(f'<rect x="{i * 32 + 256 - .5:g}" width="1.4" height="140" fill="#fff" fill-opacity="{.5 if i % 4 == 0 else .16}"/>' for i in range(-8, 13)), 256, 0)))
    for n, c, d in (('both', RED, DEEP), ('player', '#31b0d1', '#1d7f9b'), ('opponent', '#af66ce', '#7a3f96')):
        o.append((f'event {n}', *doc(14, 14, inked([(7, 1.5), (12.5, 7), (7, 12.5), (1.5, 7)], c, 5, 2.2, .3, 1))))
        for w in (8, 32, 128): o.append((f'tail {w} {n}', *doc(w, 6, box(w, 6, 1, d), 0, 3)))
    o.append(('labels', *doc(116, 134, box(116, 134) + bold('EVENT', 6, 12, .62) + ''.join(txt(n, 6, 30.5 + 12 * i, .36, '#ffd21f') for i, n in enumerate(('modifier', 'percent', 'beats', 'ease', 'side'))) + txt('now:', 6, 96.5, .36, '#ffd21f'), 0, 0)))
    o.append(('no event', *doc(116, 134, box(116, 134) + bold('NO EVENT', 6, 12, .62) + txt('V adds one here.', 6, 32, .36, '#fff') + txt('A and D go to', 6, 50, .36, '#fff') + txt('the others.', 6, 62, .36, '#fff') + txt('now:', 6, 96.5, .36, '#ffd21f'), 0, 0)))
    o.append(('help', *words([('arrows', 'walk, change'), ('A D', 'next event'), ('W S', 'which value'), ('T', 'type it'), ('V B', 'add, delete'), ('C', 'copy'), ('Q E', 'move it'), ('Z', 'grid'), ('space', 'play'), ('N', 'next song'), ('enter', 'test it'), ('X', 'save, leave')], 98, 131, 38)))
    return o


def readme(): return [('read me', *doc(300, 170, box(300, 170, 1) + bold('READ ME', 150, 55, 1.5, 'center') + txt('Open the Code tab', 150, 114, .75, '#fff', 'center') + txt('of this sprite.', 150, 138, .75, '#fff', 'center')))]
