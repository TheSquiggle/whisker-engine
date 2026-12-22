"""Letters as vectors. w: = the VCR font in white, c: = the same in red (the color effect turns it into any color),
b: = the hand-drawn letters of the base game, d: = the same in red. b2: and b3: are more drawings of b:, so the letters wobble."""
import json, os
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.transformPen import TransformPen
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
VCR = ROOT + '/assets/fonts/vcr.ttf'          # VCR OSD Mono by MrManet
INK, RED = '#000', '#ff3b3b'
CH = [chr(i) for i in range(32, 127)]


class Face:
    def __init__(self, path, cap, track=0):
        """cap = height of a capital letter in Scratch units at size 100."""
        self.f = TTFont(path); self.gs, self.cmap = self.f.getGlyphSet(), self.f.getBestCmap(); self.track = track
        p = BoundsPen(self.gs); self.gs[self.cmap[ord('H')]].draw(p); self.H = p.bounds[3]; self.k = cap / self.H

    def glyph(self, ch):
        """path (y down, baseline at 0, in units), bounds, advance"""
        g = self.gs[self.cmap[ord(ch)]]; k = self.k; m = (k, 0, 0, -k, 0, 0)
        p = SVGPathPen(self.gs, ntos=lambda v: f'{v:.2f}'.rstrip('0').rstrip('.')); g.draw(TransformPen(p, m))
        b = BoundsPen(self.gs); g.draw(TransformPen(b, m)); return p.getCommands(), b.bounds, g.width * k + self.track

    def line(self, text, x=0, y=0, size=1.0, align='left'):
        """The outline of a whole line, for pictures that contain fixed text."""
        w = sum(self.glyph(c)[2] for c in text) * size
        x -= {'left': 0, 'center': w / 2, 'right': w}[align]; out = []
        for c in text:
            d, b, a = self.glyph(c)
            if d: out.append(f'<path transform="translate({x:.2f} {y:.2f}) scale({size:g})" d="{d}"/>')
            x += a * size
        return ''.join(out), w


body = Face(VCR, 17)
SPACE = 10.5                                  # as wide as in the base game


def glyphs():
    out = []   # name, svg, centre x, centre y, advance
    art = json.load(open(ROOT + '/assets/out/menu.json', encoding='utf8'))['letters']
    empty = '<svg xmlns="http://www.w3.org/2000/svg" width="2" height="2" viewBox="0 0 2 2"></svg>'
    for tag, col, edge in (('w', '#fff', 1.7), ('c', RED, 1.7)):
        cap = body.H * body.k
        for ch in CH:
            d, b, adv = body.glyph(ch)
            if not d: out.append((f'{tag}: ', empty, 1, 1, round(adv, 2))); continue
            x0, y0, x1, y1 = b; pad = edge + .6
            # Scratch can not make a picture smaller than 5 units, so narrow letters get empty space around them.
            px, py = max(pad, 14 - (x1 - x0) / 2), max(pad, 14 - (y1 - y0) / 2); w, h = x1 - x0 + 2 * px, y1 - y0 + 2 * py
            svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w:.2f}" height="{h:.2f}" viewBox="0 0 {w:.2f} {h:.2f}"><g transform="translate({px - x0:.2f} {py - y0:.2f})">'
                   f'<path d="{d}" fill="{INK}" stroke="{INK}" stroke-width="{edge * 2}" stroke-linejoin="round"/><path d="{d}" fill="{col}"/></g></svg>')
            out.append((f'{tag}:{ch}', svg, adv / 2 - x0 + px, -cap / 2 - y0 + py, round(adv, 2)))
    for tag, key in (('b', 'b1'), ('d', 'd1'), ('b2', 'b2'), ('b3', 'b3')):
        for ch in CH:
            if ch == ' ': out.append((f'{tag}: ', empty, 1, 1, SPACE)); continue
            r = art[f'{key}:{ch}']; out.append((f'{tag}:{ch}', open(f"{ROOT}/assets/out/{r['file']}", encoding='utf8').read(), r['cx'], r['cy'], r['advance']))
    return out
