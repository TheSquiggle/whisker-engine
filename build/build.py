"""Builds the engine: compiles src/*.slate, adds costumes and sounds, writes the .sb3 and the .sprite3 templates.
usage: python3 build.py out.sb3 [layout.json]"""
import sys, os, json, hashlib, zipfile, copy, subprocess, re, io
HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.dirname(HERE)
sys.path[:0] = [HERE, ROOT + '/lang']
from slate import Project, compile_sprite, uid
from fonts import glyphs
import ui
A = os.path.expanduser('~/src/funkin.assets')
C = json.load(open(ROOT + '/assets/out/costumes.json')); COST, META = C['costumes'], C['meta']
FILES = {}      # md5ext -> bytes
P = Project()
src = lambda n: open(f'{ROOT}/src/{n}.slate').read()
COMMON, COMMAND, LAYER, CANVAS = src('common'), src('command'), src('layers'), src('canvas')
WORDS, PLAYHEAD = src('words'), src('playhead')
MENU = src('common') + '\n' + src('menu')


def asset(data, ext):
    h = hashlib.md5(data).hexdigest(); FILES[f'{h}.{ext}'] = data; return h


def costume(name, svg, cx, cy):
    """All pictures are vectors, so they are sharp in full screen too."""
    h = asset(svg.encode(), 'svg')
    return dict(name=name, bitmapResolution=1, dataFormat='svg', assetId=h, md5ext=h + '.svg', rotationCenterX=round(cx, 2), rotationCenterY=round(cy, 2))


def bitmap(name, file, cx, cy):
    d = open(f'{ROOT}/assets/out/{file}', 'rb').read(); h = asset(d, 'png'); return dict(name=name, bitmapResolution=2, dataFormat='png', assetId=h, md5ext=h + '.png', rotationCenterX=cx, rotationCenterY=cy)


def art(key): return [costume(c['name'], open(f"{ROOT}/assets/out/{c['file']}").read(), c['cx'], c['cy']) for c in COST[key]]


def drawn(rows): return [costume(*r) for r in rows]


def sound(name, file):
    d = open(f'{ROOT}/assets/snd/{file}', 'rb').read(); ext = file.split('.')[-1]; h = asset(d, ext)
    dur = float(subprocess.run(['ffprobe', '-v', 'error', '-show_entries', 'format=duration', '-of', 'csv=p=0', f'{ROOT}/assets/snd/{file}'], capture_output=True, text=True).stdout)
    return dict(name=name, assetId=h, dataFormat=ext, format='', rate=44100, sampleCount=round(dur * 44100), md5ext=f'{h}.{ext}')


HELPER = lambda: costume('size helper', *ui.doc(120, 90, ''))
EMPTY = lambda name='empty': costume(name, *ui.doc(2, 2, ''))
CODE = []


def sprite(name, code, costumes=None, sounds=(), **kw):
    t = P.sprite(name, costumes=costumes or [EMPTY()], sounds=list(sounds), **kw)
    CODE.append((t, code)); return t


# ================================================================== globals
from slate import Compiler
gl = Compiler(P, P.stage, src('globals'))
for text, *_ in gl.parse(): gl.declare(text)
setlist = lambda n, v: P.stage['lists'][P.glists[n]].__setitem__(1, v)

# ================================================================== charts
def num(x):
    s = f'{x:.2f}'.rstrip('0').rstrip('.'); return s


GAME = None
if not os.path.isdir(A):
    from fromgame import Game
    GAME = Game(ROOT)


def chart(song, diff):
    if GAME: return GAME.chart(song, diff)
    c = json.load(open(f'{A}/preload/data/songs/{song}/{song}-chart.json')); rows = []
    for n in sorted(c['notes'][diff], key=lambda n: (n['t'], n['d'])):
        lane = n['d'] + 5 if n['d'] < 4 else n['d'] - 3          # the game counts the player first, the engine the opponent
        r = f"{num(n['t'])} {lane}"
        k = n.get('k') or ''
        if n.get('l', 0) > 0 or k: r += f" {num(n.get('l', 0))}"
        if k: r += ' ' + k
        rows.append(r)
    return rows, c['scrollSpeed'][diff]


WHO = {0: 'player', 1: 'opponent', 2: 'girlfriend', 'bf': 'player', 'boyfriend': 'player', 'dad': 'opponent', 'opponent': 'opponent', 'gf': 'girlfriend', 'girlfriend': 'girlfriend'}


def events(song, zoom=1.1):
    if GAME: return GAME.events(song)
    c = json.load(open(f'{A}/preload/data/songs/{song}/{song}-chart.json')); rows = []
    for e in sorted(c['events'], key=lambda e: e['t']):
        v = e['v']; t = num(e['t'])
        if e['e'] == 'FocusCamera':
            if not isinstance(v, dict): v = {'char': v}
            r = f"{t} FocusCamera {WHO[int(v.get('char', 0))]}"
            if v.get('ease', 'CLASSIC') not in ('CLASSIC', None): r += f" {num(v.get('duration', 4) / 4)} {v['ease']}"
        elif e['e'] == 'ZoomCamera':
            z = v.get('zoom', 1) / (zoom if v.get('mode') == 'direct' else 1)
            r = f"{t} ZoomCamera {num(z)} {num(v.get('duration', 4) / 4)} {v.get('ease', 'linear')}"
        elif e['e'] == 'PlayAnimation': r = f"{t} PlayAnimation {WHO[v['target']]} {v['anim']}"
        elif e['e'] == 'ScrollSpeed':
            r = f"{t} ScrollSpeed {num(v['scroll'] / (1 if not v.get('absolute') else c['scrollSpeed']['hard']))} {num(v.get('duration', 4) / 4)} {v.get('ease', 'linear')}"
        else: raise ValueError(e)
        rows.append(r)
    return rows


def metadata(song): return GAME.meta(song) if GAME else json.load(open(f'{A}/preload/data/songs/{song}/{song}-metadata.json'))


# ================================================================== the sprites, in the order they appear in the editor
exec(open(HERE + '/content.py').read())

# ================================================================== compile
for t, code in CODE: compile_sprite(P, t, code)
stage_code = src('stagesprite')
compile_sprite(P, P.stage, stage_code)
sent, heard = set(P.sent), set(P.heard)
HOOKS = {'onCreate', 'onUpdate', 'onBeatHit', 'onStepHit', 'onNoteHit', 'onNoteMiss', 'onSongStart', 'onSongEnd', 'onCountdownTick', 'onEvent', 'onPause', 'onResume', 'onGameOver'}
print('sent but never heard:', sorted(sent - heard - HOOKS)); print('heard but never sent:', sorted(heard - sent - HOOKS))
print('unused globals:', sorted((set(P.globals) - P.used_v) | (set(P.glists) - P.used_l)))
for h in HOOKS: P.cast(h)

# ================================================================== layout (positions measured in a real Scratch editor)
order = {n: i for i, n in enumerate(LAYERS)}
ts = sorted(P.targets[1:], key=lambda t: order.get(t['name'], 99))
for i, t in enumerate(ts, 1): t['layerOrder'] = i


def fallback(t):
    x = 0
    for title, text, tops in t['_sections']:
        y = 300
        for b in tops: t['blocks'][b]['x'], t['blocks'][b]['y'] = x, y; y += 700
        x += 1600


LAY = json.load(open(sys.argv[2])) if len(sys.argv) > 2 else None
for t in P.targets:
    for n, (title, text) in enumerate(t.get('_cards', [])):
        body = title + '\n\n' + text; h = 70 + 24 * sum(max(1, -(-len(l) // 62)) for l in body.split('\n'))
        t['comments'][f'k{n}'] = dict(blockId=None, x=20 + n % 3 * 580, y=20 + n // 3 * 460, width=550, height=h, minimized=False, text=body)
for t in P.targets:
    secs = t.get('_sections') or []
    if not LAY: fallback(t); continue
    size = LAY[t['name']]; x = 0
    for si, (title, text, tops) in enumerate(secs):
        y = 0; wmax = 700
        if title:
            i = f's{si}'; body = title + ('\n\n' + text if text else '')
            h = 70 + 24 * sum(max(1, -(-len(l) // 78)) for l in body.split('\n'))
            t['comments'][i] = dict(blockId=None, x=x, y=0, width=680, height=h, minimized=False, text=body); y = h + 60
        for b in tops:
            blk = t['blocks'][b]; s = size[b]; blk['x'], blk['y'] = x, round(y)
            low = s['h']; right = s['w']
            for cid, c in t['comments'].items():
                if c['blockId'] and c['blockId'] in s['at']:
                    r = s['at'][c['blockId']]
                    if c['blockId'] == b: c['x'], c['y'] = round(x + max([s['hat']] + [q['right'] for q in s['at'].values() if q['y'] < c['height'] + 10]) + 50), round(y); s['cx'] = c['x'] - x; low = max(low, c['height']); right = max(right, s['cx'] + c['width'])
            # notes on single blocks sit to the right of the script, at the height of their block
            last = -999
            for bid, r in sorted(s['at'].items(), key=lambda kv: kv[1]['y']):
                cid = t['blocks'][bid].get('comment')
                if not cid or bid == b: continue
                c = t['comments'][cid]; hatc = t['blocks'][b].get('comment')
                floor_ = t['comments'][hatc]['height'] + 20 if hatc else 0
                yy = max(r['y'], last + 46, floor_)
                c['x'], c['y'] = round(x + max(s['hat'] + 50, r['right'] + 40)), round(y + yy)
                c['minimized'] = False; c['width'] = 420
                ln = sum(max(1, -(-len(l) // 50)) for l in c['text'].split('\n')); c['height'] = 48 + 24 * ln
                last = yy + c['height'] - 46 + 14
                low = max(low, yy + c['height']); right = max(right, c['x'] - x + c['width'])
            y += low + 90; wmax = max(wmax, right)
        x += round(wmax) + 160


def clean(t, keep=False):
    t = {k: v for k, v in t.items() if not k.startswith('_')}; return t


TW = json.dumps(dict(framerate=60, runtimeOptions=dict(maxClones=300, miscLimits=True, fencing=True), interpolation=False, turbo=False, hq=True, width=640, height=360), separators=(',', ':'))
P.stage['comments']['tw'] = dict(blockId=None, x=0, y=900, width=420, height=230, minimized=False, text='Configuration for https://turbowarp.org/\nYou can move, resize, and minimize this comment, but don\'t edit it by hand. This comment can be deleted to remove the stored settings.\n' + TW + ' // _twconfig_')
proj = dict(targets=[clean(t) for t in P.targets], monitors=[], extensions=[], meta=dict(semver='3.0.0', vm='5.0.300', agent=''))
js = json.dumps(proj, separators=(',', ':'), ensure_ascii=False)
assert all(len(v) < 10_000_000 for v in FILES.values())
def write_zip(path, name, text, files):
    with zipfile.ZipFile(path, 'w', zipfile.ZIP_DEFLATED) as z:
        z.writestr(name, text)
        for f in files: z.writestr(f, FILES[f])
write_zip(sys.argv[1], 'project.json', js, FILES)
print('project.json', round(len(js.encode()) / 1e6, 2), 'MB, blocks', sum(len(t['blocks']) for t in P.targets), ', assets', len(FILES), ', sb3', round(os.path.getsize(sys.argv[1]) / 1e6, 1), 'MB')


def export(name, path):
    """Saves one sprite as .sprite3 (what 'export this sprite' does in Scratch)."""
    t = clean(next(t for t in P.targets if t['name'] == name))
    fs = {c['md5ext'] for c in t['costumes']} | {s['md5ext'] for s in t['sounds']}
    write_zip(path, 'sprite.json', json.dumps(t, separators=(',', ':'), ensure_ascii=False), fs)


if len(sys.argv) > 3:
    os.makedirs(sys.argv[3], exist_ok=True)
    for n in ('Songs//Bopeebo', 'Songs//Modchart Demo', 'Characters//bf', 'Characters//dad', 'Characters//gf', 'Stages//mainStage', 'Weeks//Week 1', 'Scripts//Example Script', 'Scripts//Note Types'):
        export(n, f"{sys.argv[3]}/{n.split('//')[1]} ({n.split('//')[0][:-1]}).sprite3")
