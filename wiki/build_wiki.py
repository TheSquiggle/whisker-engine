"""Builds the wiki: python3 build_wiki.py OUTDIR (reads src/pages.py, assets, img and the exported sprites)"""
import sys, os, re, json, html, shutil, zipfile, base64
import markdown
H = os.path.dirname(os.path.abspath(__file__)); OUT = sys.argv[1]; TPL = sys.argv[2]
REPO = 'https://github.com/TheSquiggle/whisker-engine'          # the address of the project, used by every link to it
ns = {}; exec(open(H + '/src/pages.py').read(), ns); P = ns['P']
opts = re.findall(r'^    option\((.*)\)$', open(H + '/../src/options.slate').read(), re.M); rows = {}
for o in opts:
    a = json.loads('[' + o + ']'); rows.setdefault(a[0], []).append(a)
def shown(a):
    if a[3] == 'toggle': return 'on' if a[4] == 1 else 'off'
    if a[3] == 'choice': return a[8].split('/')[a[4]]
    return str(a[4])
OPT = ''
for sec, l in rows.items():
    if sec == 'Modifiers': continue
    if sec == 'Controls': OPT += '\n## Controls\n\nTwo keys for every lane. Choose a row, press ++enter++, then the new key. If the key was already used, the two swap.\n'; continue
    OPT += f'\n## {sec}\n\n| Option | Normal | What it does |\n|---|---|---|\n' + ''.join(f'| {a[2]} | {shown(a)} | {a[9]} |\n' for a in l)
BONUS = {'rate': 'the same as the speed', 'shuffle': '+0.05', 'hidden': '+0.1', 'drunk': '+0.1', 'tornado': '+0.15', 'mini': '+0.05', 'drain': '+0.15', 'sudden_death': '+0.1', 'practice': 'not saved', 'botplay': 'not saved'}
MODS = '| Modifier | What it does | Score |\n|---|---|---|\n' + ''.join(f'| {a[2]} | {a[9]} | {BONUS.get(a[1], "")} |\n' for a in rows['Modifiers'])
INDEX = []; os.makedirs(OUT + '/assets', exist_ok=True); os.makedirs(OUT + '/img', exist_ok=True)
KEYN = {'left': 'left', 'right': 'right', 'up': 'up', 'down': 'down'}
for i, (f, title, group, md) in enumerate(P):
    md = md.replace('@@REPO@@', REPO).replace('@@OPTIONS@@', OPT).replace('@@MODIFIERS@@', MODS)
    md = re.sub(r'\+\+([a-z0-9]+)\+\+', lambda m: '<kbd>' + (KEYN.get(m[1]) or (m[1].upper() if len(m[1]) == 1 else m[1].capitalize())) + '</kbd>', md)
    body = markdown.markdown(md, extensions=['tables', 'fenced_code', 'admonition', 'toc', 'sane_lists'], extension_configs={'toc': {'permalink': False}})
    body = re.sub(r'(<h2 id="([^"]+)">)(.*?)</h2>', r'\1\3<a class="anchor" href="#\2" aria-label="Link to this section">#</a></h2>', body)
    body = body.replace('<table>', '<div class="table"><table>').replace('</table>', '</table></div>').replace('<img alt', '<img loading="lazy" alt')
    if f != 'index': body = f'<h1>{title}</h1>\n' + body
    for part in re.split(r'(?=<h2 )', body):
        m = re.match(r'<h2 id="([^"]+)">(.*?)<a class', part); txt = html.unescape(re.sub(r'\s+', ' ', re.sub(r'<[^>]+>', ' ', part))).strip()
        if txt: INDEX.append([f, title, m[1] if m else '', html.unescape(re.sub(r'<[^>]+>', '', m[2])) if m else '', txt[:1500]])
    nav, g = '', None
    for ff, tt, gg, _ in P:
        if gg != g: nav += f'<h2>{gg}</h2>'; g = gg
        nav += f'<a href="{ff}.html"' + (' class="here" aria-current="page"' if ff == f else '') + f'>{tt}</a>'
    pn = f'<div class="next"><span>' + (f'<a href="{P[i-1][0]}.html">Back: {P[i-1][1]}</a>' if i else '') + '</span><span>' + (f'<a href="{P[i+1][0]}.html">Next: {P[i+1][1]}</a>' if i + 1 < len(P) else '') + '</span></div>'
    tools = '<script src="assets/templates.js"></script><script src="assets/sprite3.js"></script><script src="assets/convert.js"></script><script src="assets/tools.js"></script><script src="assets/exe.js"></script><script src="assets/maker.js"></script>' if group == 'Tools' else ''
    desc = html.escape(re.sub(r'\s+', ' ', re.sub(r'<[^>]+>|[#*`|]', '', md)).strip()[:150])
    open(f'{OUT}/{f}.html', 'w').write(f'''<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title + ' - Whisker Engine' if f != 'index' else 'Whisker Engine'}</title>
<meta name="description" content="{desc}">
<link rel="icon" href="assets/icon.svg">
<link rel="stylesheet" href="assets/style.css">
<script>try {{ document.documentElement.dataset.theme = localStorage.getItem('theme') || (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'); }} catch (e) {{}}</script>
</head>
<body>
<header><button class="icon" id="menu" aria-expanded="false">Menu</button><a class="logo" href="index.html"><img src="assets/logo.svg" alt="Whisker Engine" width="221" height="126"></a><div class="search"><input id="q" type="search" placeholder="Search" aria-label="Search the wiki" autocomplete="off"><div id="hits"></div></div><button class="icon" id="theme" aria-label="Switch between light and dark">Dark</button></header>
<div class="wrap">
<nav aria-label="Pages">{nav}</nav>
<main>
{body}
{pn}
</main>
</div>
<script src="assets/search.js"></script>
<script src="assets/app.js"></script>
{tools}
</body>
</html>
''')
open(OUT + '/assets/search.js', 'w').write('window.INDEX = ' + json.dumps(INDEX, ensure_ascii=False, separators=(',', ':')) + ';\n')
W = re.findall(r'<path d="([^"]{80,})"', open(H + '/assets/logo.svg', encoding='utf8').read())[6]          # the W of the logo is the icon of the tab
open(OUT + '/assets/icon.svg', 'w').write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="113 132 66 66"><g fill="#ff3fac" stroke-linejoin="round"><path stroke="#4200ff" stroke-width="15" d="{W}"/><path stroke="#000" stroke-width="9" d="{W}"/><path d="{W}"/></g></svg>')
T = {}
for k, f in (('song', 'Bopeebo (Song)'), ('character', 'dad (Character)')):
    z = zipfile.ZipFile(f'{TPL}/{f}.sprite3'); j = json.loads(z.read('sprite.json'))
    if k == 'song': T['empty'] = dict(name=j['costumes'][0]['md5ext'], data=base64.b64encode(z.read(j['costumes'][0]['md5ext'])).decode())
    else: j['costumes'] = []
    j['sounds'] = []; j['layerOrder'] = 1
    for l in j['lists'].values(): l[1] = []
    for l in j['lists'].values():
        if l[0] == 'placement': l[1] = [0, 75, 1, 0, 0, 1]
        src = None
    T[k] = j
# lists with fixed content (like the singing directions) must keep it
for k, f in (('song', 'Bopeebo (Song)'), ('character', 'dad (Character)')):
    j = json.loads(zipfile.ZipFile(f'{TPL}/{f}.sprite3').read('sprite.json'))
    for i, l in j['lists'].items():
        if l[0] not in ('chart.1', 'chart.2', 'chart.3', 'chart.4', 'events', 'animations', 'placement'): T[k]['lists'][i] = l
for k, f in (('stage', 'mainStage (Stage)'), ('week', 'Week 1 (Week)')): # only to see if a stage or week has the normal code
    j = json.loads(zipfile.ZipFile(f'{TPL}/{f}.sprite3').read('sprite.json')); j['costumes'] = []; j['sounds'] = []; j['comments'] = {}; T[k] = j
open(OUT + '/assets/templates.js', 'w').write('/* The empty song and character sprites that the makers fill in. */\nwindow.TEMPLATES = ' + json.dumps(T, separators=(',', ':'), ensure_ascii=False) + ';\n')
for f in ('style.css', 'app.js', 'convert.js', 'sprite3.js', 'tools.js', 'exe.js', 'maker.js', 'funkin.woff', 'vcr.woff', 'paper.webp', 'paper-dark.webp', 'logo.svg'): shutil.copy(f'{H}/assets/{f}', OUT + '/assets/')
used = set(re.findall(r'img/([\w.-]+)', ''.join(p[3] for p in P)))
for f in used: shutil.copy(f'{H}/img/{f}', OUT + '/img/')
open(OUT + '/.nojekyll', 'w').write('')
ids = {f: set(re.findall(r'id="([^"]+)"', open(f'{OUT}/{f}.html').read())) for f, *_ in P}
for f, *_ in P:
    for u in re.findall(r'(?:href|src)="([^"#:]*)(?:#([^"]*))?"', open(f'{OUT}/{f}.html').read()):
        t = u[0] or f + '.html'
        if not os.path.exists(f'{OUT}/{t}'): print('BROKEN', f, u)
        elif u[1] and t.endswith('.html') and u[1] not in ids[t[:-5]]: print('BAD ANCHOR', f, u)
print(len(P), 'pages', sum(os.path.getsize(os.path.join(d, x)) for d, _, fs in os.walk(OUT) for x in fs) // 1000, 'KB')
