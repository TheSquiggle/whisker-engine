"""Turns flat cartoon art into clean vector shapes.

How it works: the picture is split into its flat colors. A soft edge pixel between two colors is shared between them,
so every color gets a smooth 'how much of this pixel is mine' map. The maps are enlarged, every point goes to the color
that owns most of it, and potrace draws smooth curves around the result.
"""
import numpy as np, subprocess, hashlib, os, re, pickle
from PIL import Image, ImageFilter
CACHE = os.path.expanduser('~/en/assets/vec'); os.makedirs(CACHE, exist_ok=True)


def palette(a, tol=14, least=5, most=40):
    """The flat colors: pixels whose neighbours have the same color. a = float RGBA, premultiplied, 0..255"""
    h, w, _ = a.shape
    d = np.zeros((h, w), bool)
    if h > 2 and w > 2:
        c = a[1:-1, 1:-1]; n = np.zeros(c.shape[:2], int)
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0), (1, 1), (-1, -1), (1, -1), (-1, 1)):
            n += np.abs(a[1 + dy:h - 1 + dy, 1 + dx:w - 1 + dx] - c).max(-1) <= 5
        d[1:-1, 1:-1] = n >= 5
    px = a[d & (a[..., 3] > 10)]
    if not len(px): px = a[a[..., 3] > 10]
    if not len(px): return np.zeros((0, 4))
    q, cnt = np.unique(np.round(px / 3).astype(int), axis=0, return_counts=True)
    out, num = [], []
    for i in np.argsort(-cnt):
        c = q[i] * 3.0
        k = [j for j, o in enumerate(out) if np.abs(o - c).max() <= tol]
        if k: num[k[0]] += cnt[i]
        else: out.append(c); num.append(cnt[i])
    # exact color = average of the pixels near it
    keep = [o for _, o in sorted(((-n, tuple(o)) for o, n in zip(out, num) if n >= least))][:most]
    P = np.array(keep, float).reshape(-1, 4)
    if len(P):
        lab = np.abs(px[:, None] - P[None]).max(-1).argmin(1) if len(px) * len(P) < 4e7 else np.concatenate([np.abs(s[:, None] - P[None]).max(-1).argmin(1) for s in np.array_split(px, 40)])
        P = np.array([np.median(px[lab == i], 0) if (lab == i).any() else P[i] for i in range(len(P))])
    return P


def grow(m, r):
    m = m.copy()
    for _ in range(r):
        n = m.copy(); n[1:] |= m[:-1]; n[:-1] |= m[1:]; n[:, 1:] |= m[:, :-1]; n[:, :-1] |= m[:, 1:]; m = n
    return m


def shares(a, P):
    """For every pixel: how much of it belongs to each color. Color 0 is 'nothing' (see-through)."""
    P = np.vstack([np.zeros(4), P]); h, w, _ = a.shape; n = len(P)
    dist = np.stack([np.abs(a - p).max(-1) for p in P]); lab = dist.argmin(0); pure = dist.min(0) <= 9
    M = np.zeros((n, h, w), np.float32)
    for i in range(n): M[i][pure & (lab == i)] = 1
    near = np.stack([grow(pure & (lab == i), 2) for i in range(n)])
    best = np.full((h, w), 1e9, np.float32); bi = np.zeros((h, w), int); bj = bi.copy(); bt = np.zeros((h, w), np.float32)
    todo = ~pure; ys, xs = np.nonzero(todo)
    if len(ys):
        px = a[ys, xs]; N = near[:, ys, xs]
        b = np.full(len(ys), 1e9); I = np.zeros(len(ys), int); J = I.copy(); T = np.zeros(len(ys))
        for i in range(n):
            for j in range(i + 1, n):
                k = np.nonzero(N[i] & N[j])[0]
                if not len(k): continue
                v = P[i] - P[j]; L = (v * v).sum()
                if L < 1: continue
                t = np.clip(((px[k] - P[j]) @ v) / L, 0, 1); e = np.sqrt((((P[j] + t[:, None] * v) - px[k]) ** 2).sum(-1))
                u = e < b[k]; kk = k[u]; b[kk] = e[u]; I[kk] = i; J[kk] = j; T[kk] = t[u]
        ok = b < 60
        M[I[ok], ys[ok], xs[ok]] += T[ok]; M[J[ok], ys[ok], xs[ok]] += 1 - T[ok]
        r = np.nonzero(~ok)[0]
        if len(r): M[lab[ys[r], xs[r]], ys[r], xs[r]] = 1
    return P, M


def trace(mask, up, turd, opt):
    """potrace: a black and white mask -> svg path in source pixels"""
    h, w = mask.shape; pad = (-w) % 8
    bits = np.packbits(np.pad(mask, ((0, 0), (0, pad))), axis=1)
    r = subprocess.run(['potrace', '-s', '--flat', '-t', str(turd), '-O', str(opt), '-a', '1.05', '-u', '10', '-o', '-', '-'], input=f'P4\n{w} {h}\n'.encode() + bits.tobytes(), capture_output=True).stdout.decode()
    m = re.search(r'<path d="([^"]*)"', r, re.S)
    return m[1].replace('\n', ' ') if m else ''


NUM = re.compile(r'[a-zA-Z]|-?\d*\.?\d+')


def rescale(d, k, h, ox, oy, dec=1):
    """potrace writes tenths of a pixel with y going up. This turns them into short relative svg numbers."""
    out = []; x = y = 0.0; sx = sy = 0.0; ex = ey = 0.0   # e = where the rounded path really is
    tok = NUM.findall(d); i = 0; cmd = ''; P10 = 10 ** dec
    f = lambda v: (lambda s: s[1:] if s.startswith('0.') else '-' + s[2:] if s.startswith('-0.') else s)(('%.*f' % (dec, v)).rstrip('0').rstrip('.') if '.' in ('%.*f' % (dec, v)) else str(int(v))).replace('-0', '0') if abs(round(v, dec)) < 10 ** -dec / 2 else (lambda s: s[1:] if s.startswith('0.') else '-' + s[2:] if s.startswith('-0.') else s)(('%.*f' % (dec, v)).rstrip('0').rstrip('.') if dec else '%d' % round(v))
    def pt(px, py): return ox + px * k / 10, oy + (h * 10 - py) * k / 10
    def rel(px, py): return round(px - ex, dec), round(py - ey, dec)
    def emit(c, nums):
        s = c; prev = ''
        for v in nums:
            t = f(v); s += (' ' if prev and not t.startswith('-') and not (t.startswith('.') and '.' in prev) else '') + t; prev = t
        out.append(s)
    while i < len(tok):
        if tok[i].isalpha(): cmd = tok[i]; i += 1
        if cmd in 'zZ': out.append('z'); x, y = sx, sy; ex, ey = bx, by; continue
        if cmd in 'mM':
            nx, ny = float(tok[i]), float(tok[i + 1]); i += 2
            if cmd == 'm': nx += x; ny += y
            x, y = sx, sy = nx, ny; X, Y = pt(x, y); ex, ey = bx, by = round(X, dec), round(Y, dec); emit('M', (ex, ey)); cmd = 'l' if cmd == 'm' else 'L'; continue
        if cmd in 'lL':
            nx, ny = float(tok[i]), float(tok[i + 1]); i += 2
            if cmd == 'l': nx += x; ny += y
            x, y = nx, ny; r = rel(*pt(x, y)); ex += r[0]; ey += r[1]
            if r != (0, 0): emit('l', r)
            continue
        if cmd in 'cC':
            v = [float(t) for t in tok[i:i + 6]]; i += 6
            if cmd == 'c': v = [v[q] + (x if q % 2 == 0 else y) for q in range(6)]
            r = rel(*pt(v[0], v[1])) + rel(*pt(v[2], v[3])) + rel(*pt(v[4], v[5])); x, y = v[4], v[5]; ex += r[4]; ey += r[5]
            if any(r): emit('c', r)
            continue
        raise ValueError(cmd)
    return ''.join(out)


def blur(m, s):
    if s <= 0: return m
    r = int(3 * s + 1); k = np.exp(-np.arange(-r, r + 1) ** 2 / (2 * s * s)).astype(np.float32); k /= k.sum()
    for ax in (0, 1):
        p = np.pad(m, [(r, r) if q == ax else (0, 0) for q in (0, 1)], 'edge'); o = np.zeros_like(m)
        for i, w in enumerate(k): o += w * (p[i:i + m.shape[0]] if ax == 0 else p[:, i:i + m.shape[1]])
        m = o
    return m


def vectorize(im, up=4, turd=6, opt=1, tol=14, least=5, most=40, dec=1, colors=None, soft=.65):
    """RGBA picture -> list of (color, alpha, path) from back to front, in source pixels"""
    key = hashlib.md5(im.tobytes() + repr((im.size, up, turd, opt, tol, least, most, dec, colors, soft, 4)).encode()).hexdigest(); fn = f'{CACHE}/{key}.pkl'
    if os.path.exists(fn): return pickle.load(open(fn, 'rb'))
    im = im.convert('RGBA'); bb = im.getchannel('A').point(lambda v: 255 * (v > 6)).getbbox()
    if not bb: return []
    bb = (bb[0] - 3, bb[1] - 3, bb[2] + 3, bb[3] + 3); im = im.crop(bb)
    a = np.asarray(im).astype(np.float32); a[..., :3] *= a[..., 3:] / 255
    P = palette(a, tol, least, most) if colors is None else np.array(colors, float)
    if not len(P): return []
    P, M = shares(a, P)
    H, W = a.shape[:2]; best = None
    for i in range(len(P)):
        m = blur(np.asarray(Image.fromarray(M[i]).resize((W * up, H * up), Image.BICUBIC)), soft * up)
        if best is None: best = m.copy(); lab = np.zeros(m.shape, np.uint8)
        else: u = m > best; best[u] = m[u]; lab[u] = i
    area = np.bincount(lab.ravel(), minlength=len(P)); order = [i for i in np.argsort(-area) if i and area[i] > turd * up]
    # outlines go first: the darkest big color lies under everything, so no gaps can shine through
    lum = lambda i: P[i][:3].sum() / 3 + (255 - P[i][3])
    dark = [i for i in order[:4] if lum(i) < 40 and P[i][3] > 250]
    if dark: order.remove(dark[0]); order.insert(0, dark[0])
    out = []; rank = np.zeros(len(P), int)
    for r, i in enumerate(order): rank[i] = r + 1
    R = rank[lab]
    for r, i in enumerate(order, 1):
        m = R == r
        if P[i][3] > 250:
            later = np.isin(R, [rank[j] for j in order[r:] if P[j][3] > 250])
            m = m | (grow(m, max(2, up)) & later)     # reach a little under the colors that come later
        d = trace(m, up, turd * up * up / 4, opt)
        if not d: continue
        al = P[i][3] / 255; c = tuple(int(min(255, round(v / max(al, .01)))) for v in P[i][:3])
        out.append((c, round(al, 2), rescale(d, 1 / up, m.shape[0], bb[0], bb[1], dec)))
    pickle.dump(out, open(fn, 'wb')); return out


def hexa(c): 
    s = '%02x%02x%02x' % c
    return '#' + (s[0] + s[2] + s[4] if s[0] == s[1] and s[2] == s[3] and s[4] == s[5] else s)


def paths(shapes):
    return ''.join(f'<path fill="{hexa(c)}"' + (f' fill-opacity="{al}"' if al < .99 else '') + f' d="{d}"/>' for c, al, d in shapes)


def svg(body, w, h, vb=None):
    vb = vb or (0, 0, w, h); g = lambda v: ('%.2f' % v).rstrip('0').rstrip('.')
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="{g(w)}" height="{g(h)}" viewBox="{" ".join(g(v) for v in vb)}">{body}</svg>'
