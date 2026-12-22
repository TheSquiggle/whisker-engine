// Test rig: drives the project with a virtual clock (fast and repeatable) and simulated keys.
const { chromium } = require(process.env.PLAYWRIGHT || 'playwright');
const http = require('http'), fs = require('fs'), path = require('path');
exports.start = async (file, { fps = 30, out = '/tmp/shots', real = false, big = false, wide = false } = {}) => {
  fs.mkdirSync(out, { recursive: true });
  const srv = http.createServer((q, r) => { const u = decodeURIComponent(q.url.split('?')[0]); const p = u === '/proj.sb3' ? file : path.join(__dirname, u === '/' ? 'index.html' : u);
    fs.readFile(p, (e, d) => { if (e) { r.writeHead(404); r.end(); } else r.end(d); }); });
  await new Promise(k => srv.listen(0, k));
  const b = await chromium.launch({ executablePath: process.env.CHROME || '/usr/bin/google-chrome', args: ['--use-gl=swiftshader', '--enable-webgl', '--ignore-gpu-blocklist', '--disable-gpu-watchdog', '--autoplay-policy=no-user-gesture-required', '--mute-audio'] });
  const pg = await b.newPage({ viewport: { width: 640, height: 480 } });
  pg.on('console', m => { const t = m.text(); if (!/Translation|Canvas2D|404|AudioContext|GL Driver|GPU stall/.test(t)) console.log('[page]', t.slice(0, 200)); });
  pg.on('pageerror', e => console.log('[err]', e.message));
  await pg.goto(`http://localhost:${srv.address().port}/`);
  let t0 = Date.now(); console.log('boot', await pg.evaluate(() => window.boot('/proj.sb3')), Date.now() - t0, 'ms');
  await pg.evaluate(([fps, real, big, wide]) => {
    const rt = vm.runtime, r = vm.renderer; rt.quit && rt.quit(); clearInterval(rt._steppingInterval); rt._steppingInterval = null;
    window.FPS = fps; window.now = Date.now(); window.maxClones = 0; window.maxStep = 0; window.stepSum = 0; window.stepN = 0;
    rt.updateCurrentMSecs = () => { rt.currentMSecs = window.now; };
    rt.currentStepTime = 1000 / fps;
    r._draw = r.draw.bind(r); r.draw = () => {};
    window.V = n => Object.values(rt.getTargetForStage().variables).find(x => x.name === n);
    window.L = (sp, n) => Object.values(rt.targets.find(t => t.isOriginal && t.sprite.name === sp).variables).find(x => x.name === n).value;
    window.key = (k, d) => vm.postIOData('keyboard', { key: k, isDown: d });
    window.one = () => { window.now += 1000 / FPS; const a = performance.now(); rt._step(); const d = performance.now() - a; if (d > maxStep) { maxStep = d; window.maxAt = (V('song.time') || {}).value; } stepSum += d; stepN++; maxClones = Math.max(maxClones, rt._cloneCounter); if (window.watch) watch(); };
    window.run = async s => { const n = Math.round(s * FPS); for (let i = 0; i < n; i++) { one(); await 0; await 0; } };
    if (wide) r.setStageSize(-320, 320, -180, 180); window.BIG = big; if (wide) r.resize(big ? 1280 : 640, big ? 720 : 360); else if (big) r.resize(960, 720); window.pic = () => { r._draw(); return document.getElementById('c').toDataURL(BIG ? 'image/webp' : 'image/png', .92); };
    if (!real) vm.greenFlag();
  }, [fps, real, big, wide]);
  const T = { pg, b,
    run: async s => { for (; s > 0; s -= 5) await pg.evaluate(x => window.run(x), Math.min(s, 5)); },
    down: k => pg.evaluate(k => key(k, true), k), up: k => pg.evaluate(k => key(k, false), k),
    tap: async (k, wait = 0.3) => { await pg.evaluate(async ([k, w]) => { key(k, true); await run(0.07); key(k, false); await run(w); }, [k, wait]); },
    get: n => pg.evaluate(n => V(n) && V(n).value, n), list: (s, n) => pg.evaluate(([s, n]) => s ? L(s, n) : V(n).value, [s, n]),
    set: (n, v) => pg.evaluate(([n, v]) => { V(n).value = v; }, [n, v]),
    shot: async n => { const d = await pg.evaluate(() => pic()); fs.writeFileSync(`${out}/${n}.${big ? 'webp' : 'png'}`, Buffer.from(d.split(',')[1], 'base64')); },
    stats: () => pg.evaluate(() => { const o = { maxClones, maxStep: +maxStep.toFixed(1), maxAt: window.maxAt, avg: +(stepSum / stepN).toFixed(2), threads: vm.runtime.threads.length }; maxStep = stepSum = stepN = maxClones = 0; return o; }),
    until: async (expr, max = 60) => pg.evaluate(async ([e, m]) => { const f = new Function('return ' + e); for (let i = 0; i < m * FPS; i++) { if (f()) return i / FPS; one(); await 0; await 0; } return -1; }, [expr, max]),
    end: async () => { await Promise.race([b.close(), new Promise(k => setTimeout(k, 2000))]); process.exit(0); } };
  return T;
};
