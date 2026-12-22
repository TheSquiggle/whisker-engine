// runs the same command list as the native player and writes the same dumps. args: sb3 script outdir
const { start } = require('./rig.js'); const fs = require('fs'); const [f, sc, out, wide] = process.argv.slice(2);
const G = require('./go.js');
const K = { right_arrow: 'ArrowRight', left_arrow: 'ArrowLeft', up_arrow: 'ArrowUp', down_arrow: 'ArrowDown', enter: 'Enter', space: ' ', escape: 'Escape' };
(async () => { fs.mkdirSync(out, { recursive: true }); const t = await start(f, { fps: 60, out, big: true, wide: wide == 1 });
  // gliding looks at the clock of the computer, so that one has to follow the virtual clock too
  await t.pg.evaluate(() => { const one0 = window.one; let a = performance.now(); Date.now = () => window.now + (performance.now() - a); window.one = () => { a = performance.now(); one0(); }; });
  for (const l of fs.readFileSync(sc, 'utf8').split('\n')) { const w = l.split('|')[0].trim().split(/\s+/); if (!w[0]) continue; const k = K[w[1]] || w[1];
    if (w[0] == 'run') await t.run(+w[1]); else if (w[0] == 'tap') await t.tap(k, +(w[2] || .3)); else if (w[0] == 'set') await t.set(w[1], isNaN(w[2]) ? w[2] : +w[2]); else if (w[0] == 'human') await G.human(t, +w[1]);
    else if (w[0] == 'until') console.log(w[1], await t.until(`String(V('${w[1]}').value)=='${w[2]}'`, +(w[3] || 60))); else if (w[0] == 'at') await t.pg.evaluate(async s => { for (let i = 0; i < 20000 && V('song.time').value < s * 1000; i++) { one(); await 0; await 0; } }, +w[1]);
    else if (w[0] == 'answer') await t.pg.evaluate(a => vm.runtime.emit('ANSWER', a), w.slice(1).join(' '));
    else if (w[0] == 'mouse') await t.pg.evaluate(([x, y]) => { window.mp = { x: x + 240, y: 180 - y, canvasWidth: 480, canvasHeight: 360 }; vm.postIOData('mouse', mp); }, [+w[1], +w[2]]);
    else if (w[0] == 'press') await t.pg.evaluate(d => vm.postIOData('mouse', { ...window.mp, isDown: d }), w[1] == '1');
    else if (w[0] == 'get') console.log(w[1], '=', await t.get(w[1])); else if (w[0] == 'shot') await t.shot(w[1].replace('.png', ''));
    else if (w[0] == 'vars') fs.writeFileSync(out + '/' + w[1], await t.pg.evaluate(() => { let a = '', b = ''; for (const v of Object.values(vm.runtime.getTargetForStage().variables)) { if (v.type === '') a += v.name + '\t' + v.value + '\n'; if (v.type === 'list') b += '[' + v.name + ']\t' + v.value.join('\u0001') + '\n'; } return a + b; }));
    else if (w[0] == 'sprites') fs.writeFileSync(out + '/' + w[1], await t.pg.evaluate(() => { let o = ''; const rt = vm.runtime; for (const x of rt.executableTargets.filter(x => x.visible && !x.isStage)) { const e = x.effects; o += [x.sprite.name, x.getCostumes()[x.currentCostume].name, x.x.toFixed(3), x.y.toFixed(3), x.size.toFixed(3), x.direction.toFixed(3), JSON.stringify([e.color, e.fisheye, e.whirl, e.pixelate, e.mosaic, e.brightness, e.ghost])].join('\t') + '\n'; } return o; }));
  } await t.end(); })().catch(e => { console.log('ERR', e.message); process.exit(1); });
