"""The menu art of the base game as costumes: lettering, week titles, arrows, checkboxes, the pencil drawing.
usage: python menuart.py IMAGES_FOLDER OLD_IMAGES_FOLDER   (the images folders of a Psych Engine and of an old FNF build)
Output: assets/out/Menu/* and assets/out/menu.json. build.py only needs that output."""
import sys, os, re, json, html
import numpy as np
from PIL import Image
from scipy import ndimage as nd
from trace import outline
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__))); OUT = ROOT + '/assets/out/Menu'; IMG, OLD = sys.argv[1:3]; os.makedirs(OUT, exist_ok=True)
U = .375                      # Scratch units per game pixel
rows = []; letters = {}
INK = '#000'
g = lambda v: ('%.2f' % v).rstrip('0').rstrip('.')


def atlas(path):
    im = Image.open(path + '.png').convert('RGBA'); o = {}
    for t in re.findall(r'<SubTexture ((?:\w+="[^"]*"\s*)+)', open(path + '.xml', encoding='utf8', errors='replace').read()):
        a = {k: html.unescape(v) for k, v in re.findall(r'(\w+)="([^"]*)"', t)}; n = lambda k, d=0: int(float(a.get(k, d))); w, h = n('width'), n('height')
        p = im.crop((n('x'), n('y'), n('x') + w, n('y') + h)); f = Image.new('RGBA', (n('frameWidth', w) or w, n('frameHeight', h) or h)); f.paste(p, (-n('frameX'), -n('frameY'))); o[a['name']] = f
    return o


def parts(im):
    a = np.asarray(im).astype(float) / 255; return a[..., 3], a[..., :3].mean(-1) * a[..., 3], a
path = lambda f, col, **k: (lambda d: f'<path fill="{col}" fill-rule="evenodd" d="{d}"/>' if d else '')(outline(f, **k))


def put(name, body, w, h, cx=None, cy=None, k=U, into=rows, **more):
    """w, h, cx, cy in game pixels"""
    fn = re.sub(r'\W+', '_', name) + ('_' + '_'.join(str(ord(c)) for c in name if not c.isalnum() and c != ' ') if into is not rows else '') + '.svg'; fn = fn.lower(); W, H = w * k, h * k
    open(f'{OUT}/{fn}', 'w', encoding='utf8', newline='').write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{g(W)}" height="{g(H)}" viewBox="0 0 {g(W)} {g(H)}"><g transform="scale({k:g})">{body}</g></svg>')
    r = dict(name=name, file='Menu/' + fn, cx=round((w / 2 if cx is None else cx) * k, 2), cy=round((h / 2 if cy is None else cy) * k, 2), **more)
    into.append(r) if into is rows else into.__setitem__(name, r)


def two_tone(im, light='#fff', dark=INK):
    """White words with a black edge, or black words with a white edge."""
    al, lum, _ = parts(im); edge = al > .9; rim = nd.binary_dilation(al < .5, iterations=5) & edge; outer_dark = lum[rim].mean() < .5
    return path(al, dark if outer_dark else light) + path(lum if outer_dark else al - lum, light if outer_dark else dark)


# ------------------------------------------------------------------ the words of the main menu, three drawings each
def blobs(im):
    """The separate letters of a word, from left to right: (field, left, top)"""
    al, lum, _ = parts(im); rim = nd.binary_dilation(al < .5, iterations=5) & (al > .9); fill = lum if lum[rim].mean() < .5 else np.clip(al - lum, 0, 1); lab, n = nd.label(fill > .5); o = []
    if lum[rim].mean() >= .5: fill = fill * nd.binary_erosion(al > .5, iterations=3)
    lab, n = nd.label(fill > .5)
    for i, s in enumerate(nd.find_objects(lab), 1):
        m = lab == i
        if m.sum() < 60: continue
        y0, y1, x0, x1 = max(0, s[0].start - 2), s[0].stop + 2, max(0, s[1].start - 2), s[1].stop + 2; near = nd.binary_dilation(m[y0:y1, x0:x1], iterations=2); o.append((fill[y0:y1, x0:x1] * near, x0, y0))
    return sorted(o, key=lambda b: b[1])


def spell(got, edge, light, seed):
    """Puts letters next to each other and draws one edge around all of them. got = [(field, x, y)]"""
    P = edge + 6; x0 = min(b[1] for b in got) - P; y0 = min(b[2] for b in got) - P; W = max(b[1] + b[0].shape[1] for b in got) + P - x0; H = max(b[2] + b[0].shape[0] for b in got) + P - y0; f = np.zeros((int(H), int(W)))
    for b, x, y in got: s = f[int(y - y0):int(y - y0) + b.shape[0], int(x - x0):int(x - x0) + b.shape[1]]; np.maximum(s, b, out=s)
    d = nd.distance_transform_edt(f < .5); r = np.random.default_rng(seed); wob = nd.zoom(r.normal(0, 1, (H // 18 + 3, W // 18 + 3)), 18, order=3)[:int(H), :int(W)]
    e = nd.gaussian_filter(np.clip(edge + 1.3 * wob - d + .5, 0, 1), 1.1); a, b = (INK, '#fff') if light else ('#fff', INK); return path(e, a, tol=.5) + path(f, b), int(W), int(H)


psy = lambda n: atlas(f'{IMG}/mainmenu/menu_{n}'); old = atlas(f'{OLD}/FNF_main_menu_assets'); cred = psy('credits')
pick = lambda d, key: [v for k, v in sorted(d.items()) if k.startswith(key)]
def three(l):
    """The drawings of a loop without the repeats"""
    o = []
    for im in l:
        if not any(im.tobytes() == q.tobytes() for q in o): o.append(im)
    return (o * 3)[:3]
WORDS = {'story': (pick(old, 'story mode basic'), pick(old, 'story mode white')), 'freeplay': (pick(old, 'freeplay basic'), pick(old, 'freeplay white')), 'options': (pick(old, 'options basic'), pick(old, 'options white')),
         'credits': (pick(cred, 'credits idle'), pick(cred, 'credits selected'))}
WORDS = {k: tuple(three(x) for x in v) for k, v in WORDS.items()}
for w, sets in WORDS.items():
    for kind, l in zip(('', ' on'), sets):
        for i, im in enumerate(l, 1): put(f'menu {w}{kind} {i}', two_tone(im), *im.size)
for kind, st in ((0, ''), (1, ' on')):
    for i in range(3):
        story, opt = blobs(WORDS['story'][kind][i]), blobs(WORDS['options'][kind][i])
        if i == 0 and '-v' in sys.argv: print(kind, 'freeplay', [(b[1], b[2], b[0].shape) for b in blobs(WORDS['freeplay'][kind][i])], 'story', [(b[1], b[2], b[0].shape) for b in story], 'options', [(b[1], b[2], b[0].shape) for b in opt])
        S, T, o, R, Y, M, o2, D, E = story; O, Pp, Tt, *ii, Oo, N, Ss = opt; ii = sorted(ii, key=lambda b: b[2]); edge = 13 if kind else 8; gap = 5 if kind else 3
        base = lambda b: b[2] + b[0].shape[0]; line = base(M)
        def row(seq):
            # Every letter moves to the left until it almost touches the one before it, like letters drawn by hand.
            right = np.full(460, -1e9); got = []
            for group, up in seq:
                l = min(b[1] for b in group); bottom = max(base(b) for b in group); left = np.full(460, 1e9); own = np.full(460, -1e9)
                for b in group:
                    y0 = b[2] - bottom + 400 - up; m = b[0] > .5
                    for r in range(m.shape[0]):
                        q = np.nonzero(m[r])[0]
                        if len(q): left[y0 + r] = min(left[y0 + r], b[1] - l + q[0]); own[y0 + r] = max(own[y0 + r], b[1] - l + q[-1])
                x = max(0, int(np.max(nd.maximum_filter1d(right, 15) - left)) + gap + 4) if got else 0
                for b in group: got.append((b[0], x + b[1] - l, b[2] - bottom + 400 - up))
                right = np.maximum(right, own + x)
            return got
        for word, seq in (('modes', [([M], 0), ([o2], 7), ([D], 1), ([E], 0), ([Ss], 1)]), ('editors', [([E], 0), ([D], 2), (ii, 0), ([Tt], 1), ([Oo], 3), ([R], 0), ([Ss], 2)])):
            body, W, H = spell(row(seq), edge, kind, i + 7 * kind); put(f'menu {word}{st} {i + 1}', body, W, H)
        # PLAY is the second half of FREEPLAY
        all_ = blobs(WORDS['freeplay'][kind][i]); half = all_[-4 if kind else -3:]; body, W, H = spell([(b[0], b[1], b[2]) for b in half], edge, kind, i + 7 * kind); put(f'menu play{st} {i + 1}', body, W, H)

# ------------------------------------------------------------------ the bold letters: every one has several drawings
A = atlas(f'{IMG}/alphabet'); J = json.load(open(f'{IMG}/alphabet.json', encoding='utf8'))['characters']; rgb = '#ff3b3b'
for c in [chr(i) for i in range(33, 127)]:
    info = J.get(c, {}); base = info.get('animation', c.lower()) + ' bold instance 1'; fr = pick(A, base)
    if c == '=': fr = pick(A, '- bold instance 1')
    if c == '`': fr = pick(A, 'apostrophe bold instance 1')
    if not fr: print('no letter for', c); continue
    up = 8 if c == '=' else 40 if c == '`' else info.get('bold', [0, 0])[1]
    for i, im in enumerate((fr * 3)[:3], 1):
        if c == '=': two = Image.new('RGBA', (im.width, im.height * 2 + 2)); two.paste(im, (0, 0)); two.paste(im, (0, im.height + 2)); im = two
        w, h = im.size; al, lum, _ = parts(im); e, d = outline(al), outline(lum)
        for tag, col in (('b', '#fff'), ('d', rgb)):
            if tag == 'd' and i > 1: continue
            px = max(0, 16 - w / 2); py = max(0, 16 - h / 2)
            put(f'{tag}{i}:{c}', f'<g fill-rule="evenodd" transform="translate({g(px)} {g(py)})"><path d="{e}"/><path fill="{col}" d="{d}"/></g>', w + 2 * px, h + 2 * py, w / 2 + px, h + up + py - 35, into=letters, advance=round(w * U, 2))

# ------------------------------------------------------------------ the title screen, story menu and options
E = atlas(f'{IMG}/titleEnter')
for n, key, col in (('enter idle 1', 'ENTER IDLE0000', rgb), ('enter pressed 1', 'ENTER PRESSED0000', '#fff'), ('enter pressed 2', 'ENTER PRESSED0001', '#fff')): im = E[key]; box = E['ENTER PRESSED0000'].getbbox(); im = im.crop((box[0] - 8, box[1] - 8, box[2] + 8, box[3] + 8)); put(n, path(parts(im)[0], col, tol=.25), *im.size)
C = atlas(f'{IMG}/campaign_menu_UI_assets')
for n, key in (('arrow', 'arrow right0000'), ('arrow push', 'arrow push right0000')):
    im = C[key]; al, lum, a = parts(im); put(n, path(al, '#fff' if 'push' in n else '#0ff'), *im.size)
for n, col in (('easy', '#0f0'), ('normal', '#ff0'), ('hard', '#f00')): im = Image.open(f'{IMG}/menudifficulties/{n}.png').convert('RGBA'); put(f'level {n}', path(parts(im)[0], col), *im.size)
for n in ('tutorial', 'week1'): im = Image.open(f'{IMG}/storymenu/{n}.png').convert('RGBA'); put(f'title {n}', path(parts(im)[0], '#fff'), *im.size)


def flat(im, colors):
    """A drawing with a few flat colors: the first one lies under everything."""
    al, _, a = parts(im); cs = np.array([[int(c[i:i + 2], 16) / 255 for i in (1, 3, 5)] for c in colors]); d = np.stack([((a[..., :3] - c) ** 2).sum(-1) for c in cs]); lab = d.argmin(0); out = path(al, colors[0])
    for i, c in enumerate(colors[1:], 1): out += path(nd.gaussian_filter(((lab == i) & (al > .5)).astype(float), .6), c)
    return out


K = atlas(f'{IMG}/checkboxanim'); ink, white, orange, yellow = '#000000', '#ffffff', '#ee7a14', '#ffcc11'
im = K['checkbox0000']; mx, my = im.width / 2, im.height / 2; put('check off', flat(im, [ink, white, orange, yellow]), *im.size)
# The centre point is the middle of the empty box in every picture, so the box stays where it is.
im = K['checkbox finish0000']; put('check on', flat(im, [ink, white, orange, yellow]), *im.size, mx + 3.4, my + 11.65)
for i in range(5): im = K[f'checkbox anim{i * 2:04}']; put(f'check {i + 1}', flat(im, [ink, white, orange, yellow]), *im.size, mx + 38.45, my + 25.3)
im = Image.open(f'{IMG}/Menu_Tracks.png').convert('RGBA'); put('tracks', path(parts(im)[0], '#e55777', tol=.25), *im.size)
im = Image.open(f'{IMG}/menubackgrounds/menu_stage.png').convert('RGBA'); a = np.asarray(im).astype(float) / 255; al = a[..., 3]
under = np.array([0xf9, 0xcf, 0x51]) / 255; mix = (a[..., :3] * al[..., None] + under * (1 - al[..., None])).mean(-1); put('band', f'<path fill="#f9cf51" d="M0 0H{im.width}V{im.height}H0z"/>' + path(np.clip((under.mean() - mix) / (under.mean() - np.percentile(mix, 1)), 0, 1), '#b89a3e', tol=.6), *im.size)

# ------------------------------------------------------------------ the pencil drawing behind the menus, turned so that its paper is red: the color effect makes every other color
hsv = np.asarray(Image.open(f'{IMG}/menuBG.png').convert('RGB').convert('HSV')).astype(int).copy(); paper = int(np.median(hsv[..., 0])); hsv[..., 0] = (hsv[..., 0] - paper) % 256
im = Image.fromarray(hsv.astype(np.uint8), 'HSV').convert('RGB'); im.quantize(96, dither=Image.Dither.NONE).save(OUT + '/paper.png', optimize=True); rows.append(dict(name='paper', file='Menu/paper.png', cx=im.width / 2, cy=im.height / 2, bitmap=2)); print('paper hue', paper / 256 * 200, os.path.getsize(OUT + '/paper.png'))
im = Image.open(f'{IMG}/menuDesat.png').convert('L').point(lambda v: round(v * .24)); im.quantize(32, dither=Image.Dither.NONE).save(OUT + '/paper dark.png', optimize=True); rows.append(dict(name='paper dark', file='Menu/paper dark.png', cx=im.width / 2, cy=im.height / 2, bitmap=2))
json.dump(dict(costumes=rows, letters=letters), open(ROOT + '/assets/out/menu.json', 'w', encoding='utf8', newline=''), ensure_ascii=False, indent=0)
tot = sum(os.path.getsize(f'{OUT}/{f}') for f in os.listdir(OUT)); print(len(rows), 'pictures', len(letters), 'letters', tot // 1000, 'KB')
