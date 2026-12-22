// close look at splashes, covers and holds. args: file out
const { start } = require('./rig.js'); const G = require('./go.js'); const [f, out] = process.argv.slice(2);
(async () => { const t = await start(f, { out, big: true, wide: true, fps: 60 }); await G.toFreeplay(t); await G.play(t, 1, 1); await t.set('play.botplay', 1);
  let got = {}; for (let i = 0; i < 60 * 16 && Object.keys(got).length < 12; i++) { const r = await t.pg.evaluate(async () => { one(); await 0; await 0; const o = []; for (const c of vm.runtime.targets) if (c.visible && !c.isOriginal && c.sprite.name == 'Gameplay//Splashes') { const n = c.sprite.costumes_[c.currentCostume].name, st = vm.runtime.targets.find(s => !s.isOriginal && s.sprite.name == 'Gameplay//Strums' && Math.abs(s.x - c.x) < 4 && s.visible); o.push([n, c.x, c.y, c.size, st && st.x, st && st.y, st && st.size, st && st.sprite.costumes_[st.currentCostume].name]); } return o; });
    for (const x of r) if (!got[x[0]] && /splash|cover|end/.test(x[0])) { got[x[0]] = 1; await t.shot(x[0].replace(/ /g, '_')); console.log(JSON.stringify(x)); } }
  await t.end(); })();
