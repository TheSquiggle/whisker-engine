// Tutorial from the menus to the end, girlfriend is the opponent
const { start } = require('./rig.js'); const G = require('./go.js');
(async () => { const t = await start('/tmp/b.sb3', { fps: 30, out: '/tmp/tut' }); await G.toFreeplay(t); await G.play(t, 0, 1); await G.human(t, 0); console.log(await t.get('song.id'), JSON.stringify(await t.list(null, 'role.id')));
  for (const s of [6, 20, 40, 200]) { await G.at(t, s); await t.shot('t' + s); console.log(s, await t.get('song.time'), await t.get('play.score'), await t.get('play.misses'), await t.get('game.state')); if (await t.get('game.state') !== 'play') break; } await t.run(3); await t.shot('end'); console.log(await t.get('game.state'), JSON.stringify(await t.stats())); await t.end(); })();
