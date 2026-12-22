// modchart demo through menus + pause
const { start } = require('./rig.js');
(async () => { const t = await start('/tmp/b.sb3', { fps: 30, out: '/tmp/demo' });
  await t.run(1.5); await t.tap('Enter', 0.5); await t.tap('Enter', 2.2); await t.tap('ArrowDown'); await t.tap('Enter', 2.2); await t.tap('ArrowUp', 1.5); await t.tap('Enter', 1.5); await t.set('play.botplay', 1);
  for (const b of [10,26,34,42,58,64,73,78,84,90,100,110,122,130,137,150]) { await t.until(`V('beat.current').value>=${b}`, 60); await t.run(0.2); await t.shot('b' + String(b).padStart(3, '0')); if (b % 4 == 2) console.log(b, await t.get('play.combo'), await t.get('play.misses'), JSON.stringify(await t.stats())); }
  await t.end(); })();
