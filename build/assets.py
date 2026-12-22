"""Turns the base game's art into vector costumes. Output: assets/out/<sprite>/<n>.svg + costumes.json"""
import sys, os, json, re, shutil
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from atlas import Sparrow, Animate, m3d, mat_mul, load_img
from vector import vectorize, paths, svg, hexa
import numpy as np
from multiprocessing import Pool
from PIL import Image, ImageDraw
A = os.path.expanduser('~/src/funkin.assets')
OUT = os.path.expanduser('~/en/assets/out'); WHAT = sys.argv[1:]
U = 0.375                     # Scratch units per game pixel (a 1280 px wide game on a 480 wide stage)
BIG = 1.4                     # costumes are drawn a bit larger than they are shown, so zooming in stays sharp
M, META = {}, {}
g2 = lambda v: ('%.2f' % v).rstrip('0').rstrip('.').replace('-0', '0') if abs(v) < .005 else ('%.2f' % v).rstrip('0').rstrip('.')


def save(sprite, name, body, x0, y0, x1, y1, cx, cy, k, extra=0):
    """body is in source pixels, (x0 y0 x1 y1) its box, (cx cy) the centre point, k = costume units per source pixel"""
    x0 -= 1 + extra; y0 -= 1 + extra; x1 += 1 + extra; y1 += 1 + extra
    L = M.setdefault(sprite, []); d = f'{OUT}/{sprite}'; os.makedirs(d, exist_ok=True); w, h = (x1 - x0) * k, (y1 - y0) * k
    fn = f'{sprite}/{len(L)}.svg'
    open(f'{OUT}/{fn}', 'w').write(svg(f'<g transform="matrix({g2(k) if k * 100 == round(k * 100) else round(k, 5)} 0 0 {round(k, 5)} {g2(-x0 * k)} {g2(-y0 * k)})">{body}</g>', w, h))
    L.append(dict(name=name, file=fn, cx=round((cx - x0) * k, 2), cy=round((cy - y0) * k, 2), w=round(w, 1), h=round(h, 1)))


def flat(sprite, name, im, cx, cy, k, **kw):
    """A whole picture as one costume."""
    s = vectorize(im, **kw); bb = im.getchannel('A').point(lambda v: 255 * (v > 6)).getbbox() or (0, 0, 1, 1)
    save(sprite, name, paths(s), *bb, cx, cy, k)


# ---------------------------------------------------------------- characters: every frame is put together from traced pieces
def tint(rgb, al, c):
    """The color effects of Adobe Animate."""
    if not c: return rgb, al
    m = c.get('M'); r = list(rgb)
    if m in ('CA', 'Alpha'): al *= c.get('AM', 1)
    elif m in ('AD', 'Advanced'):
        r = [max(0, min(255, int(v * c.get(q + 'M', 1) + c.get(q + 'O', 0)))) for v, q in zip(r, 'RGB')]; al = max(0, min(1, al * c.get('AM', 1) + c.get('AO', 0) / 255))
    elif m in ('CBRT', 'Brightness'):
        b = c.get('BRT', 0); r = [int(v + (255 - v) * b) if b > 0 else int(v * (1 + b)) for v in r]
    elif m in ('T', 'Tint'):
        tc = c.get('TC', '#000000'); t = c.get('TM', 0); r = [int(v * (1 - t) + int(tc[1 + 2 * i:3 + 2 * i], 16) * t) for i, v in enumerate(r)]
    return tuple(r), al


class Pieces(Animate):
    """Like Animate, but remembers the names of the pieces instead of drawing them."""
    def sprite_img(self, name): return name
    def shapes(self, name): return vectorize(Animate.sprite_img(self, name) if name not in self._cache else self._cache[name])
    def frame(self, f):
        items = []; self.draw_tl(self.main, f, (1, 0, 0, 1, 0, 0), items)
        body = ''; xs = []; ys = []
        for name, m, c in items:
            img, s = self.sprites[name]; w, h = (s['h'], s['w']) if s.get('rotated') else (s['w'], s['h'])
            sh = [(*tint(rgb, al, c), d) for rgb, al, d in self.shapes(name)]
            sh = [q for q in sh if q[1] > .02]
            if not sh: continue
            body += f'<g transform="matrix({" ".join(("%.4f" % v).rstrip("0").rstrip(".") for v in m[:4])} {g2(m[4])} {g2(m[5])})">{paths(sh)}</g>'
            for px, py in ((0, 0), (w, 0), (0, h), (w, h)): xs.append(m[0] * px + m[2] * py + m[4]); ys.append(m[1] * px + m[3] * py + m[5])
        if not xs: return '', (0, 0, 1, 1)
        return body, (min(xs), min(ys), max(xs), max(ys))


def frames_of(atlas, prefix, idx):
    lab = {k.replace(' ', ''): v for k, v in atlas.labels().items()}; s, n = lab[prefix.replace(' ', '')]
    return [s + i for i in (idx or range(n)) if i < n]


ATL = {}
def get(p):
    if p not in ATL: ATL[p] = Pieces(f'{A}/shared/images/{p}')
    return ATL[p]


def character(cid, place, skip=()):
    d = json.load(open(f'{A}/preload/data/characters/{cid}.json')); main = get(d['assetPath'].split(':')[1])
    idle = next(a for a in d['animations'] if a['name'] in ('idle', 'danceRight' if cid == 'gf' else 'idle'))
    ref = Animate(f"{A}/shared/images/{d['assetPath'].split(':')[1]}"); im, ox, oy = ref.render_symbol(None, frames_of(main, idle['prefix'], idle.get('frameIndices'))[0])
    bb = im.getchannel('A').getbbox(); fx, fy = (bb[0] + bb[2]) / 2 - ox, bb[3] - oy; W, H = bb[2] - bb[0], bb[3] - bb[1]     # feet: bottom centre of the idle pose
    offs = d.get('offsets', [0, 0]); rows = []; total = 0
    for a in d['animations']:
        if a['name'] in skip: continue
        at = get(a['assetPath'].split(':')[1]) if 'assetPath' in a else main
        fr = [at.frame(f) for f in frames_of(at, a['prefix'], a.get('frameIndices'))]
        while len(fr) > 1 and not a.get('looped') and fr[-1][0] == fr[-2][0]: fr.pop()
        fps = 24
        if len(fr) > 1 and all(fr[i][0] == fr[min(i + 1, len(fr) - 1)][0] for i in range(0, len(fr), 2)): fr = fr[::2]; fps = 12
        ao = a.get('offsets', [0, 0])
        for n, (body, box) in enumerate(fr, 1): save(cid, f"{a['name']} {n}", body, *box, fx + offs[0] + ao[0], fy - H / 2 + offs[1] + ao[1], U * BIG)     # the centre point is the middle of the idle pose
        total += len(fr); rows.append((a['name'], fps, int(bool(a.get('looped'))), 0, 0))
    st = json.load(open(f'{A}/preload/data/stages/mainStage.json'))['characters'][place]
    ic = Image.open(f'{A}/preload/images/icons/icon-{cid}.png').convert('RGBA'); n = ic.width // 150
    for i in range(2): flat(cid, f'icon {i + 1}', ic.crop((150 * min(i, n - 1), 0, 150 * min(i, n - 1) + 150, 150)), 75, 75, U * BIG)
    META[cid] = dict(rows=rows, h=H, dcamx=d['cameraOffsets'][0], dcamy=d['cameraOffsets'][1]); print(cid, total, 'frames', W, H)


def warm(job):
    """Traces one picture ahead of time, so that all processor cores have something to do."""
    kind, p, n = job
    if kind == 'piece': vectorize(Animate.sprite_img(WARM.setdefault(p, Animate(p)), n))
WARM = {}


def spar(p): return Sparrow(f'{A}/{p}.png', f'{A}/{p}.xml')


def characters():
    jobs = [('piece', f'{A}/shared/images/characters/{c}', n) for c in ('bf', 'bf-death', 'dad', 'gf') for n in Animate(f'{A}/shared/images/characters/{c}').sprites]
    with Pool(4) as p: p.map(warm, jobs, chunksize=4)
    character('bf', 'bf', skip=('fakeoutDeath',)); character('dad', 'dad'); character('gf', 'gf')


def stage():
    OX, OY = 660, 560; st = json.load(open(f'{A}/preload/data/stages/mainStage.json')); layers = []
    for p in st['props']:
        im = Image.open(f"{A}/shared/images/{p['assetPath']}.png").convert('RGBA'); s = p['scale'][0]; sf = p['scroll'][0]; W, H = im.size
        # only the part the camera can ever see is kept, because Scratch gives every costume the same number of pixels
        half = 860 / s if p['name'] != 'stageCurtains' else 900 / s; mid = W / 2; x0, x1 = max(0, int(mid - half)), min(W, int(mid + half))
        im = im.crop((x0, 0, x1, H))
        if p['name'] == 'stageFront': im = im.resize((int(im.width * 1.16), H), Image.LANCZOS)  # a wider floor, so widescreen never shows its edge
        k = min(1000 / im.width, U * BIG * s)
        body = paths(vectorize(im, up=2, turd=8, tol=9, dec=1)); save('mainStage', p['name'], body, 1, 1, im.width - 1, H - 1, im.width / 2, H / 2, k)
        X = (p['position'][0] + (x0 + x1) / 2 * s - OX) * U + U * (OX - 640) * (1 - sf); Y = -((p['position'][1] + H * s / 2 - OY) * U + U * (OY - 360) * (1 - sf))
        layers.append((p['name'], round(X, 1), round(Y, 1), sf, round(U * s / k * 100, 2)))
    META['layers'] = layers
    META['places'] = {k: [round((v['position'][0] - OX) * U, 1), round(-(v['position'][1] - OY) * U, 1), v['cameraOffsets'][0] * U, -v['cameraOffsets'][1] * U] for k, v in st['characters'].items()}


DIR = ['Left', 'Down', 'Up', 'Right']; COL = ['Purple', 'Blue', 'Green', 'Red']
def glow(shapes, color, sizes=((34, .10), (24, .14), (14, .22), (7, .35))):
    d = shapes[0][2]; return ''.join(f'<path fill="{color}" fill-opacity="{o}" stroke="{color}" stroke-opacity="{o}" stroke-width="{w}" stroke-linejoin="round" d="{d}"/>' for w, o in sizes)


def notes():
    S = 0.7 * U * BIG; nt = spar('shared/images/notes')
    for d in DIR:
        im = nt.render(nt.by_prefix(f'note{d}')[0])[0]; flat('Notes', f'note {d.lower()}', im, im.width / 2, im.height / 2, S)
    hold = Image.open(f'{A}/shared/images/NOTE_hold_assets.png').convert('RGBA')
    for i, d in enumerate(DIR):
        body = hold.crop((104 * i, 0, 104 * i + 52, 87)); tail = hold.crop((104 * i + 52, 0, 104 * i + 104, 64)); row = [body.getpixel((x, 40)) for x in range(52)]
        # the long part is just upright stripes: find their edges in one row of pixels
        runs = []
        for x, c in enumerate(row):
            if runs and max(abs(c[q] - runs[-1][2][q]) for q in range(4)) < 26: runs[-1][1] = x + 1
            else: runs.append([x, x + 1, c])
        runs = [r for r in runs if r[1] - r[0] >= 2 and r[2][3] > 200]; mid = [(runs[q][1] + runs[q + 1][0]) / 2 for q in range(len(runs) - 1)]; e = [runs[0][0] - .5] + mid + [runs[-1][1] + .5]
        for units in (32, 8):
            h = units / (0.7 * U); b = ''.join(f'<rect x="{g2(e[q])}" y="-1" width="{g2(e[q + 1] - e[q] + (1 if q + 1 < len(runs) else 0))}" height="{g2(h + 2)}" fill="{hexa(tuple(r[2][:3]))}"/>' for q, r in enumerate(runs))
            save('Notes', f'hold{units} {d.lower()}', b, 0, 0, 52, h, 26, h / 2, S)
            M['Notes'][-1]
        flat('Notes', f'tail {d.lower()}', tail, 26, 0, S)
    sl = spar('shared/images/noteStrumline'); LIGHT = dict(Left='#e76bff', Down='#19c8ff', Up='#3dff4a', Right='#ff3b4e')
    for d in DIR:
        for a in ('static', 'press'):
            for n, f in enumerate(sl.by_prefix(f'{a}{d}0'), 1): im = sl.render(f)[0]; flat('Strums', f'{a} {d.lower()} {n}', im, im.width / 2, im.height / 2, S)
        # the lit arrows get a real glow instead of a traced one
        im = nt.render(nt.by_prefix(f'note{d}')[0])[0]; sh = vectorize(im); cx, cy = im.width / 2, im.height / 2; bright = LIGHT[d]
        for n, (wh, gs) in enumerate(((.92, 1.35), (.72, 1.15), (.6, 1), (.55, .9)), 1):
            c = tuple(int(int(bright[q:q + 2], 16) * (1 - wh) + 255 * wh) for q in (1, 3, 5)); edge = tuple(int(int(bright[q:q + 2], 16) * .45) for q in (1, 3, 5))
            def recolor(rgb):
                l = sum(rgb) / 3; return (255, 255, 255) if l > 235 else edge if l < 75 else c
            body = glow(sh, bright, [(w * gs, o) for w, o in ((40, .08), (28, .12), (17, .2), (8, .35))]) + paths([(recolor(r), al, p) for r, al, p in sh])
            bb = im.getchannel('A').getbbox(); save('Strums', f'confirm {d.lower()} {n}', body, *bb, cx, cy, S, extra=28)


def splashes():
    # the middle of the strum inside each picture, worked out from the positions in Strumline.hx of the base game
    sp = spar('shared/images/noteSplashes'); kw = dict(up=3, tol=60, least=3, most=5, soft=.8, turd=4)
    for d, c in zip(DIR, COL):
        for v in (1, 2):
            for n, f in enumerate(sp.by_prefix(f'note impact {v} {c.lower()}') or sp.by_prefix(f'note impact {v}  {c.lower()}'), 1):
                im = sp.render(f)[0]; flat('Splashes', f'splash {d.lower()} {v} {n}', im, im.width / 2 + 4.2, im.height / 2 - .6, U * BIG, **kw)
        hc = spar(f'shared/images/holdCover{c}')
        for nm, k in (('cover', f'holdCover{c}'), ('end', f'holdCoverEnd{c}')):
            for n, f in enumerate(hc.by_prefix(k), 1): im = hc.render(f)[0]; flat('Splashes', f'{nm} {d.lower()} {n}', im, im.width / 2 + 12.6, im.height / 2 - 44.8, U * BIG, **kw)


def popups():
    for r in ('sick', 'good', 'bad', 'shit'):
        im = Image.open(f'{A}/preload/images/ui/popup/funkin/{r}.png').convert('RGBA')
        if r == 'shit':       # Scratch is for all ages: a bar over the middle letters
            bb = im.getchannel('A').getbbox(); w = bb[2] - bb[0]; h = bb[3] - bb[1]; ImageDraw.Draw(im).rectangle((bb[0] + w * .27, bb[1] + h * .36, bb[0] + w * .70, bb[1] + h * .64), fill=(0, 0, 0, 255))
        flat('Ratings', r if r != 'shit' else 'awful', im, im.width / 2, im.height / 2, .65 * U * BIG)
    for n in range(10): im = Image.open(f'{A}/preload/images/ui/popup/funkin/num{n}.png').convert('RGBA'); flat('Ratings', f'num {n}', im, im.width / 2, im.height / 2, .45 * U * BIG)
    for n in ('ready', 'set', 'go'): im = Image.open(f'{A}/shared/images/ui/countdown/funkin/{n}.png').convert('RGBA'); flat('Countdown', n, im, im.width / 2, im.height / 2, U * 1.1)


def title():
    lb = spar('preload/images/logoBumpin'); fr = lb.by_prefix('logo bumpin'); im = lb.render(fr[-1])[0]; flat('Title', 'logo', im, im.width / 2, im.height / 2, U * .95)
    gd = spar('preload/images/gfDanceTitle'); fs = gd.by_prefix('gfDance')
    global GF; GF = [gd.render(f)[0] for f in fs]
    with Pool(4) as p: p.map(vectorize, GF)
    for n, im in enumerate(GF, 1): flat('Title', f'gf {n}', im, im.width / 2, im.height / 2, U)
    # the sketch behind the menus: only its lines, as one see-through shape
    im = Image.open(f'{A}/preload/images/menuDesat.png').convert('L'); a = np.asarray(im).astype(float); paper = np.median(a); print('paper', paper, a.min(), a.max(), im.size)
    al = np.clip((paper - a - 14) * 3.2, 0, 255).astype(np.uint8); L = Image.new('RGBA', im.size, (0, 0, 0, 0)); L.putalpha(Image.fromarray(al))
    from vector import trace, rescale, blur
    m = blur(np.asarray(Image.fromarray(al).resize((im.width * 2, im.height * 2), Image.BICUBIC)).astype(np.float32), 1.1) > 105
    d = rescale(trace(m, 2, 30, 1.2), .5, m.shape[0], 0, 0, 0); k = 520 / im.width
    save('Backdrop', 'sketch', f'<path fill="#120a1c" d="{d}"/>', 0, 0, *im.size, im.width / 2, im.height / 2, k)


ALL = dict(characters=characters, stage=stage, notes=notes, splashes=splashes, popups=popups, title=title)
if __name__ == '__main__':
    fn = f'{OUT}/costumes.json'; old = json.load(open(fn)) if os.path.exists(fn) else dict(costumes={}, meta={})
    for n in WHAT or ALL: ALL[n]()
    old['costumes'].update(M); old['meta'].update(META); json.dump(old, open(fn, 'w'))
    for k, v in M.items(): s = [os.path.getsize(f"{OUT}/{c['file']}") for c in v]; print(k, len(v), 'costumes', sum(s) // 1000, 'KB, biggest', max(s) // 1000, 'KB; size', max(c['w'] for c in v), max(c['h'] for c in v))
