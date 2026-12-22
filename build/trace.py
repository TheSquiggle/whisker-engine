"""Turns the edge of a shape into smooth curves. Works on soft edges, so a small picture still gives a clean outline.
field = numbers from 0 to 1, how much of every pixel belongs to the shape. The outline runs where it is one half."""
import numpy as np
from skimage.measure import find_contours


def bez(c, t): t = np.asarray(t)[:, None]; return (1 - t) ** 3 * c[0] + 3 * t * (1 - t) ** 2 * c[1] + 3 * t * t * (1 - t) * c[2] + t ** 3 * c[3]


def fit(p, a, b, tol, out, depth=0):
    """Schneider's curve fitting: one cubic curve through the points p with the directions a and b at its ends, or two halves."""
    n = len(p); L = np.linalg.norm(p[-1] - p[0])
    if n < 3 or depth > 24: out.append((p[0], p[0] + a * L / 3, p[-1] + b * L / 3, p[-1])); return
    d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))]
    if d[-1] == 0: return
    u = d / d[-1]
    for _ in range(4):
        B1, B2 = 3 * u * (1 - u) ** 2, 3 * u * u * (1 - u); A1, A2 = a[None] * B1[:, None], b[None] * B2[:, None]
        q = p - (((1 - u) ** 3 + B1)[:, None] * p[0] + (B2 + u ** 3)[:, None] * p[-1])
        c11, c12, c22, x1, x2 = (A1 * A1).sum(), (A1 * A2).sum(), (A2 * A2).sum(), (A1 * q).sum(), (A2 * q).sum(); det = c11 * c22 - c12 * c12
        l, r = ((x1 * c22 - x2 * c12) / det, (c11 * x2 - c12 * x1) / det) if abs(det) > 1e-9 else (0, 0)
        if l < .02 * L or r < .02 * L or l > 4 * d[-1] or r > 4 * d[-1]: l = r = d[-1] / 3
        c = np.array([p[0], p[0] + a * l, p[-1] + b * r, p[-1]]); e = ((bez(c, u) - p) ** 2).sum(1); k = int(e.argmax())
        if e[k] < tol * tol: out.append(tuple(c)); return
        d1 = 3 * ((1 - u) ** 2)[:, None] * (c[1] - c[0]) + 6 * (u * (1 - u))[:, None] * (c[2] - c[1]) + 3 * (u * u)[:, None] * (c[3] - c[2])
        d2 = 6 * (1 - u)[:, None] * (c[2] - 2 * c[1] + c[0]) + 6 * u[:, None] * (c[3] - 2 * c[2] + c[1]); g = bez(c, u) - p
        h = (d1 * d1).sum(1) + (g * d2).sum(1); u = np.clip(u - np.where(np.abs(h) > 1e-9, (g * d1).sum(1) / np.where(np.abs(h) > 1e-9, h, 1), 0), 0, 1); u = np.maximum.accumulate(u); u[0], u[-1] = 0, 1
    k = min(max(k, 1), n - 2); w = 3; t = p[max(0, k - w)] - p[min(n - 1, k + w)]; m = np.linalg.norm(t); t = t / m if m else np.array([1., 0.])
    fit(p[:k + 1], a, t, tol, out, depth + 1); fit(p[k:], -t, b, tol, out, depth + 1)


def corners(p, reach, sharp):
    """Points of a closed line where it turns sharply."""
    n = len(p); r = min(reach, n // 6)
    if r < 1: return []
    v, w = p - np.roll(p, r, 0), np.roll(p, -r, 0) - p; c = (v * w).sum(1) / np.maximum(1e-9, np.linalg.norm(v, axis=1) * np.linalg.norm(w, axis=1)); ang = np.degrees(np.arccos(np.clip(c, -1, 1)))
    return [i for i in range(n) if ang[i] > sharp and ang[i] >= max(ang[(i + j) % n] for j in range(-r, r + 1))]


def outline(field, tol=.35, least=12, reach=4, sharp=52, level=.5, x=0, y=0, dec=1):
    """-> an svg path in pixels. Holes work with fill-rule evenodd."""
    f = lambda v: ('%.*f' % (dec, v)).rstrip('0').rstrip('.') if dec else str(int(round(v))); f2 = lambda v: '0' if f(v) in ('-0', '') else f(v); P = lambda q: f'{f2(q[0])} {f2(q[1])}'; out = ''
    for c in find_contours(np.pad(np.asarray(field, float), 1), level):
        c = c[:, ::-1] - .5 + (x, y)
        if len(c) < 5 or abs(np.sum(c[:-1, 0] * c[1:, 1] - c[1:, 0] * c[:-1, 1])) / 2 < least: continue
        c = c[:-1]; k = corners(c, reach, sharp); smooth = not k
        if smooth: k = [0]
        c = np.roll(c, -k[0], 0); k = [i - k[0] for i in k] + [len(c)]; c = np.vstack([c, c[:1]]); seg = []
        for a, b in zip(k, k[1:]):
            q = c[a:b + 1]; w = min(3, len(q) - 1); t0, t1 = q[w] - q[0], q[-1 - w] - q[-1]
            if smooth: t0 = c[min(3, len(c) - 1)] - c[-1 - min(3, len(c) - 1)]; t1 = -t0
            fit(q, t0 / max(1e-9, np.linalg.norm(t0)), t1 / max(1e-9, np.linalg.norm(t1)), tol, seg)
        if seg: out += 'M' + P(seg[0][0]) + ''.join(f'C{P(s[1])} {P(s[2])} {P(s[3])}' for s in seg) + 'z'
    return out
