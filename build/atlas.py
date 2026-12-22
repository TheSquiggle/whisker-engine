"""Sparrow (XML) and Adobe Animate (Animation.json + spritemap) atlas readers.

Both produce 'frames' as (PIL RGBA image of the untrimmed frame box, origin_x, origin_y)
where origin is the position (in image px) of the sprite's (x, y) draw point, i.e. the
frame-local point (0, 0) for Sparrow, and the symbol registration point for Animate.
"""
import re, json, os, math
import xml.etree.ElementTree as ET
from PIL import Image

_img_cache = {}


def load_img(path):
    if path not in _img_cache:
        _img_cache[path] = Image.open(path).convert('RGBA')
    return _img_cache[path]


class Sparrow:
    kind = 'sparrow'

    def __init__(self, png, xml):
        self.png = png
        self.img = load_img(png)
        root = ET.fromstring(open(xml, encoding='utf-8-sig').read())
        self.frames = []
        for st in root.iter('SubTexture'):
            a = st.attrib
            f = dict(name=a['name'], x=int(float(a['x'])), y=int(float(a['y'])), w=int(float(a['width'])), h=int(float(a['height'])),
                     fx=float(a.get('frameX', 0)), fy=float(a.get('frameY', 0)), rot=a.get('rotated') == 'true')
            f['fw'] = float(a.get('frameWidth', f['w'])); f['fh'] = float(a.get('frameHeight', f['h']))
            if f['rot']:
                if 'frameWidth' not in a: f['fw'], f['fh'] = f['h'], f['w']
            self.frames.append(f)

    def first_size(self):
        f = self.frames[0]
        return f['fw'], f['fh']

    def by_prefix(self, prefix, indices=None):
        # flixel addByPrefix: names starting with prefix, sorted by trailing number
        fr = [f for f in self.frames if f['name'].startswith(prefix)]

        def num(f):
            m = re.search(r'(\d+)$', f['name'][len(prefix):])
            return int(m.group(1)) if m else 0
        fr.sort(key=num)
        if indices:
            # addByIndices: frames named prefix + %04d index
            byname = {}
            for f in fr:
                m = re.search(r'(\d+)$', f['name'][len(prefix):])
                if m: byname.setdefault(int(m.group(1)), f)
            out = []
            for i in indices:
                if i in byname: out.append(byname[i])
            return out
        return fr

    def render(self, f):
        """Untrimmed frame box image; returns (img, ox, oy) with origin (0,0) of the box."""
        if f['w'] <= 0 or f['h'] <= 0:   # broken/empty frames in some mod atlases
            return Image.new('RGBA', (max(1, int(round(f['fw'] or 1))), max(1, int(round(f['fh'] or 1)))), (0, 0, 0, 0)), 0.0, 0.0
        if f['rot']:
            im = self.img.crop((f['x'], f['y'], f['x'] + f['w'], f['y'] + f['h'])).rotate(90, expand=True)   # flixel: width/height = atlas region
        else:
            im = self.img.crop((f['x'], f['y'], f['x'] + f['w'], f['y'] + f['h']))
        W, H = max(1, int(round(f['fw']))), max(1, int(round(f['fh'])))
        # flixel does not clip a trimmed frame to frameWidth/Height: content that spills past the
        # box (frameX + width > frameWidth) is still drawn, so grow the box right/down to keep it
        W = max(W, int(round(-f['fx'])) + im.width)
        H = max(H, int(round(-f['fy'])) + im.height)
        box = Image.new('RGBA', (W, H), (0, 0, 0, 0))
        box.paste(im, (int(round(-f['fx'])), int(round(-f['fy']))))
        return box, 0.0, 0.0

    def key(self, f):
        return (self.png, f['x'], f['y'], f['w'], f['h'], f['fx'], f['fy'], f['fw'], f['fh'], f['rot'])

    def anim_frames(self, prefix, indices=None):
        return [(self.key(f), f) for f in self.by_prefix(prefix, indices)]


def mat_mul(a, b):
    # 2D affine as (a, b, c, d, tx, ty): x' = a x + c y + tx ; y' = b x + d y + ty
    return (a[0] * b[0] + a[2] * b[1], a[1] * b[0] + a[3] * b[1],
            a[0] * b[2] + a[2] * b[3], a[1] * b[2] + a[3] * b[3],
            a[0] * b[4] + a[2] * b[5] + a[4], a[1] * b[4] + a[3] * b[5] + a[5])


def m3d(m):
    if isinstance(m, list) and len(m) == 6: return tuple(m)
    if isinstance(m, dict):
        return (m['a'], m['b'], m['c'], m['d'], m['tx'], m['ty'])
    return (m[0], m[1], m[4], m[5], m[12], m[13])


class Animate:
    """Adobe Animate texture atlas (unoptimized JSON as used by FlxAnimate)."""
    kind = 'animate'

    def __init__(self, folder):
        self.folder = folder
        self.d = json.load(open(f'{folder}/Animation.json', encoding='utf-8-sig'))
        self.sprites = {}
        for fn in sorted(os.listdir(folder)):
            if re.match(r'spritemap\d*\.json$', fn):
                sm = json.load(open(f'{folder}/{fn}', encoding='utf-8-sig'))
                png = f"{folder}/{sm['meta']['image']}" if 'meta' in sm and 'image' in sm['meta'] else f'{folder}/{fn[:-5]}.png'
                img = load_img(png)
                for s in sm['ATLAS']['SPRITES']:
                    s = s['SPRITE']
                    self.sprites[s['name']] = (img, s)
        self.symbols = {}
        for s in self.d.get('SD', {}).get('S', []):
            self.symbols[s['SN']] = s['TL']
        self.main = self.d['AN']['TL']
        self.main_name = self.d['AN'].get('SN')
        self._cache = {}

    def sprite_img(self, name):
        if name in self._cache: return self._cache[name]
        img, s = self.sprites[name]
        im = img.crop((s['x'], s['y'], s['x'] + s['w'], s['y'] + s['h']))
        if s.get('rotated'):
            im = im.rotate(90, expand=True)
        self._cache[name] = im
        return im

    @staticmethod
    def tl_length(tl):
        n = 0
        for L in tl['L']:
            for fr in L['FR']:
                n = max(n, fr['I'] + fr['DU'])
        return n

    def labels(self):
        """frame labels on the main timeline -> (start, length)."""
        out = {}
        for L in self.main['L']:
            for fr in L['FR']:
                if fr.get('N'):
                    out[fr['N']] = (fr['I'], fr['DU'])
        return out

    def draw_tl(self, tl, f, mat, out, color=None, depth=0):
        # layers are listed top-first: draw bottom-up
        for L in reversed(tl['L']):
            if L.get('LT') == 'Clp': continue  # masks unsupported (rare)
            fr = None
            for x in L['FR']:
                if x['I'] <= f < x['I'] + x['DU']:
                    fr = x; break
            if fr is None: continue
            local = f - fr['I']
            for e in fr['E']:
                if 'ASI' in e:
                    a = e['ASI']
                    m = mat_mul(mat, m3d(a.get('M3D') or a['MX']))
                    out.append((self.sprite_img(a['N']), m, color))
                elif 'SI' in e:
                    s = e['SI']
                    sub = self.symbols.get(s['SN'])
                    if sub is None: continue
                    n = self.tl_length(sub)
                    ff = s.get('FF', 0)
                    lp = s.get('LP', 'LP')
                    if s.get('ST') in ('B', 'button'): lp = 'SF'
                    if lp == 'SF': sf = ff
                    elif lp == 'PO': sf = min(ff + local, n - 1)
                    else: sf = (ff + local) % max(1, n)
                    m = mat_mul(mat, m3d(s.get('M3D') or s['MX']))
                    c = color
                    if 'C' in s: c = s['C']
                    self.draw_tl(sub, sf, m, out, c, depth + 1)

    def render_symbol(self, name, f):
        tl = self.main if name is None else self.symbols[name]
        items = []
        self.draw_tl(tl, f, (1, 0, 0, 1, 0, 0), items)
        return compose(items)

    def symbol_len(self, name):
        tl = self.main if name is None else self.symbols[name]
        return self.tl_length(tl)


def apply_color(im, c):
    if not c: return im
    mode = c.get('M')
    if mode in ('CA', 'Alpha'):
        a = c.get('AM', 1)
        if a >= 1: return im
        r, g, b, al = im.split()
        al = al.point(lambda v: int(v * a))
        return Image.merge('RGBA', (r, g, b, al))
    if mode in ('AD', 'Advanced'):
        r, g, b, al = im.split()
        r = r.point(lambda v: max(0, min(255, int(v * c.get('RM', 1) + c.get('RO', 0)))))
        g = g.point(lambda v: max(0, min(255, int(v * c.get('GM', 1) + c.get('GO', 0)))))
        b = b.point(lambda v: max(0, min(255, int(v * c.get('BM', 1) + c.get('BO', 0)))))
        al = al.point(lambda v: max(0, min(255, int(v * c.get('AM', 1) + c.get('AO', 0)))))
        return Image.merge('RGBA', (r, g, b, al))
    if mode in ('CBRT', 'Brightness'):
        br = c.get('BRT', 0)
        r, g, b, al = im.split()
        if br > 0: f = lambda v: int(v + (255 - v) * br)
        else: f = lambda v: int(v * (1 + br))
        return Image.merge('RGBA', (r.point(f), g.point(f), b.point(f), al))
    if mode in ('T', 'Tint'):
        tc = c.get('TC', '#000000'); tm = c.get('TM', 0)
        tr, tg, tb = int(tc[1:3], 16), int(tc[3:5], 16), int(tc[5:7], 16)
        r, g, b, al = im.split()
        return Image.merge('RGBA', (r.point(lambda v: int(v * (1 - tm) + tr * tm)), g.point(lambda v: int(v * (1 - tm) + tg * tm)),
                                    b.point(lambda v: int(v * (1 - tm) + tb * tm)), al))
    return im


def compose(items):
    """items: (img, affine, color). Returns (img, ox, oy) where (ox,oy) is the symbol origin in image px."""
    if not items:
        return Image.new('RGBA', (1, 1), (0, 0, 0, 0)), 0.0, 0.0
    xs, ys = [], []
    for im, m, c in items:
        w, h = im.size
        for (px, py) in ((0, 0), (w, 0), (0, h), (w, h)):
            xs.append(m[0] * px + m[2] * py + m[4]); ys.append(m[1] * px + m[3] * py + m[5])
    x0, y0 = math.floor(min(xs)), math.floor(min(ys))
    x1, y1 = math.ceil(max(xs)), math.ceil(max(ys))
    W, H = max(1, x1 - x0), max(1, y1 - y0)
    canvas = Image.new('RGBA', (W, H), (0, 0, 0, 0))
    for im, m, c in items:
        im = apply_color(im, c)
        a, b, cc, d, tx, ty = m
        tx -= x0; ty -= y0
        det = a * d - b * cc
        if abs(det) < 1e-9: continue
        # inverse affine for PIL (output -> input)
        ia, ib, ic, id_ = d / det, -b / det, -cc / det, a / det
        itx = -(ia * tx + ic * ty); ity = -(ib * tx + id_ * ty)
        layer = im.transform((W, H), Image.AFFINE, (ia, ic, itx, ib, id_, ity), resample=Image.BICUBIC)
        canvas = Image.alpha_composite(canvas, layer)
    return canvas, float(-x0), float(-y0)
