// plays a song from the menus with botplay. args: file wide row right times
const { start } = require('./rig.js'); const G = require('./go.js'); const [f, wide, row, right, times, card] = process.argv.slice(2);
(async () => { const t = await start(f, { out: '/tmp/g' + wide, big: true, wide: wide == 1 }); if (card) await G.card(t, +card); else await G.toFreeplay(t);
  for (let i = 0; i < +row; i++) await t.tap('ArrowDown', .15); for (let i = 0; i < +right; i++) await t.tap('ArrowRight', .15); await t.run(.5); await t.tap('Enter', .9); await t.shot('00load'); console.log(await t.until("V('song.running').value==1", 8)); await t.set('play.botplay', 1); await t.stats();
  for (const s of times.split(',')) { await t.until(`V('song.time').value>=${+s * 1000}`, 130); await t.shot('p' + String(s).replace('-', 'm').padStart(5, '0')); console.log(s, await t.get('game.state'), await t.get('song.id'), 'score', await t.get('play.score'), 'miss', await t.get('play.misses'), 'hp', await t.get('play.health'), JSON.stringify(await t.stats())); }
  await t.end(); })();
