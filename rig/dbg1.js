const { start } = require('./rig.js'); const G = require('./go.js');
(async () => { const t = await start('/tmp/a.sb3', { out: '/tmp/d', big: true, wide: true }); await G.toFreeplay(t); await t.tap('ArrowDown', 1.5); await t.shot('free');
 console.log(await t.pg.evaluate(() => JSON.stringify(vm.runtime.targets.filter(x => /Characters|Text|Overlay|Paint/.test(x.sprite.name)).map((x, i) => { const g = n => { const v = Object.values(x.variables).find(q => q.name === n); return v && v.value; }; return [x.sprite.name, x.isOriginal, x.visible, Math.round(x.x), Math.round(x.y), x.size, g('my.role'), g('my.found'), g('my.nr'), x.getLayerOrder(), x.getCostumes()[x.currentCostume].name, x.effects.ghost]; }).filter(x => /Characters/.test(x[0]) || x[1]))));
 await t.end(); })();
