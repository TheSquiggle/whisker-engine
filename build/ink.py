"""Shapes that look drawn by hand: uneven ink lines, flat colors, a few pencil strokes. The same seed always gives the same drawing.
Colored parts are red, the color effect of Scratch turns them into every other color."""
import math, random
RED, DEEP, INK, PAPER = '#ff3b3b', '#c8202f', '#000', '#fff'
n = lambda v: ('%.1f' % v).rstrip('0').rstrip('.').replace('-0', '0') if abs(v) < .05 else ('%.1f' % v).rstrip('0').rstrip('.')


def wave(r, step):
    """A soft random line: wave(x) is between about -1 and 1 and changes every `step` units."""
    v = {}
    def f(x):
        i = math.floor(x / step); t = x / step - i; t = t * t * (3 - 2 * t)
        for k in (i, i + 1): v.setdefault(k, r.uniform(-1, 1))
        return v[i] * (1 - t) + v[i + 1] * t
    return f


def smooth(p, closed=False):
    """A curve through all points."""
    m = len(p); g = lambda i: p[i % m] if closed else p[max(0, min(m - 1, i))]; o = ''
    for i in range(m if closed else m - 1):
        a, b, c, d = g(i - 1), g(i), g(i + 1), g(i + 2)
        o += 'C' + ' '.join(n(v) for v in (b[0] + (c[0] - a[0]) / 6, b[1] + (c[1] - a[1]) / 6, c[0] - (d[0] - b[0]) / 6, c[1] - (d[1] - b[1]) / 6, c[0], c[1]))
    return o


def grow(p, d):
    """Moves every edge of a convex shape outwards by d. The points go around clockwise."""
    L = []
    for (x0, y0), (x1, y1) in zip(p, p[1:] + p[:1]):
        l = math.hypot(x1 - x0, y1 - y0); nx, ny = (y1 - y0) / l * d, -(x1 - x0) / l * d; L.append((x0 + nx, y0 + ny, x1 + nx, y1 + ny))
    o = []
    for a, b in zip(L[-1:] + L[:-1], L):
        ax, ay, bx, by = a[2] - a[0], a[3] - a[1], b[2] - b[0], b[3] - b[1]; k = ax * by - ay * bx
        t = ((b[0] - a[0]) * by - (b[1] - a[1]) * bx) / k; o.append((a[0] + t * ax, a[1] + t * ay))
    return o


def shape(p, seed, amp=.8, r=3, step=22):
    """The outline of a shape with straight sides, drawn without a ruler."""
    R = random.Random(seed); o = ''; m = len(p); ends = []
    for i in range(m):
        (x0, y0), (x1, y1) = p[i], p[(i + 1) % m]; l = math.hypot(x1 - x0, y1 - y0); ux, uy = (x1 - x0) / l, (y1 - y0) / l; q = min(r, l / 3); f = wave(R, step); k = max(2, round((l - 2 * q) / 12)); e = []
        for j in range(k + 1): s = q + (l - 2 * q) * j / k; h = amp * f(s); e.append((x0 + ux * s + uy * h, y0 + uy * s - ux * h))
        ends.append(e)
    o = f'M{n(ends[0][0][0])} {n(ends[0][0][1])}'
    for i, e in enumerate(ends):
        o += smooth(e); c = p[(i + 1) % m]; t = ends[(i + 1) % m][0]; o += f'Q{n(c[0] + R.uniform(-.5, .5) * amp)} {n(c[1] + R.uniform(-.5, .5) * amp)} {n(t[0])} {n(t[1])}'
    return o + 'Z'


fill = lambda d, c, op=1: f'<path fill="{c}"{f""" fill-opacity="{op:g}" """ if op < 1 else ""} d="{d}"/>'


def inked(p, col, seed, w=4, amp=.9, r=4, ink=INK):
    """A colored shape with an ink line around it. The line is thicker in some places because both edges are drawn on their own."""
    return fill(shape(grow(p, w / 2), seed, amp, r + w / 2), ink) + fill(shape(grow(p, -w / 2), seed + 500, amp, max(1, r - w / 2)), col)


def lean(x, y, w, h, s):
    """A leaning box: s = how far the top leans to the right."""
    return [(x + s, y), (x + s + w, y), (x + w, y + h), (x, y + h)]


def stroke(x0, y0, x1, y1, w, col, seed, bend=0, op=1):
    """One pull of a pencil or brush: thin at the start, thick in the middle, thin at the end."""
    R = random.Random(seed); l = math.hypot(x1 - x0, y1 - y0); ux, uy = (x1 - x0) / l, (y1 - y0) / l; f, g = wave(R, l / 3), wave(R, l / 5); k = max(3, round(l / 16)); a, b = [], []
    for i in range(k + 1):
        t = i / k; h = bend * math.sin(math.pi * t) + .03 * l * f(t * l) * .4; e = w / 2 * min(1, 5 * t + .15, 4 * (1 - t) + .1) * (1 + .25 * g(t * l)); x, y = x0 + ux * t * l + uy * h, y0 + uy * t * l - ux * h
        a.append((x + uy * e, y - ux * e)); b.append((x - uy * e, y + ux * e))
    p = a + b[::-1]; return fill(f'M{n(p[0][0])} {n(p[0][1])}' + smooth(p, True) + 'Z', col, op)


def hatch(x, y, w, h, col, seed, gap=5, thick=1.1, op=1, tilt=.8):
    """Pencil strokes next to each other, like the shadows in the drawing behind the menus."""
    R = random.Random(seed); o = ''; k = int(w / gap)
    for i in range(k):
        t = i / max(1, k - 1); a = h * (.55 + .45 * math.sin(math.pi * min(1, t * 1.1 + .1))) * R.uniform(.75, 1); x0 = x + i * gap + R.uniform(-1, 1); y0 = y + (h - a) * R.uniform(.2, .8)
        o += stroke(x0 + a * tilt, y0, x0, y0 + a, thick * R.uniform(.7, 1.3), col, seed * 100 + i, R.uniform(-1, 1.5), op)
    return o


def round_shape(cx, cy, r, seed, amp=1.2, step=30, squash=1):
    R = random.Random(seed); f = wave(R, step); l = 2 * math.pi * r; k = max(10, round(l / 14)); p = []
    for i in range(k): a = 2 * math.pi * i / k; q = r + amp * (f(l * i / k) * (1 - i / k) + f(l * i / k - l) * (i / k)); p.append((cx + q * math.cos(a), cy + q * math.sin(a) * squash))
    return f'M{n(p[0][0])} {n(p[0][1])}' + smooth(p, True) + 'Z'


def splat(cx, cy, r, seed, col, arms=13):
    """Thrown paint: a blob with drops that run out of it in all directions."""
    R = random.Random(seed); o = fill(round_shape(cx, cy, r * .66, seed, r * .05, r * .5), col); at = lambda a, q, s=0: (cx + q * math.cos(a) - s * math.sin(a), cy + q * math.sin(a) + s * math.cos(a))
    for i in range(arms):
        a = 2 * math.pi * (i + R.uniform(-.3, .3)) / arms; far = r * R.choice((.8, .86, .94, 1)); e = r * R.uniform(.045, .085); foot = r * R.uniform(.17, .24); neck = e * .62; q = r * .72
        p = [at(a, r * .5, -foot * 1.2), at(a, r * .63, -foot * .75), at(a, q, -neck * 1.2), at(a, far - e * 1.6, -neck), at(a, far - e * .5, -e), at(a, far + e * .6, 0), at(a, far - e * .5, e), at(a, far - e * 1.6, neck), at(a, q, neck * 1.2), at(a, r * .63, foot * .75), at(a, r * .5, foot * 1.2)]
        o += fill(f'M{n(p[0][0])} {n(p[0][1])}' + smooth(p, True) + 'Z', col)
        if R.random() < .55: x, y = at(a + R.uniform(-.06, .06), far + r * R.uniform(.12, .2)); o += fill(round_shape(x, y, r * R.uniform(.02, .045), seed * 50 + i, .3, 6), col)
    return o


def rough_line(x0, x1, y0, y1, seed, amp=1.2, step=26):
    """Points of a line from left to right, drawn by hand."""
    f = wave(random.Random(seed), step); k = max(3, round((x1 - x0) / 14)); return [(x0 + (x1 - x0) * i / k, y0 + (y1 - y0) * i / k + amp * f((x1 - x0) * i / k)) for i in range(k + 1)]


def band(top, bottom, col, op=1):
    """The area between two lines."""
    b = bottom[::-1]; return fill(f'M{n(top[0][0])} {n(top[0][1])}' + smooth(top) + f'L{n(b[0][0])} {n(b[0][1])}' + smooth(b) + 'Z', col, op)
