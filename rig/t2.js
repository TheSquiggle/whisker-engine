// plays a song with botplay, started through the menus
const { start } = require('./rig.js');
const [file, down, level, fps, times, opts] = process.argv.slice(2);
(async () => { const t = await start(file, { fps: +fps || 30, out: '/tmp/play' });
  await t.run(1.5); await t.tap('Enter', 0.5); await t.tap('Enter', 2.2);
  if (opts) { await t.tap('ArrowDown'); await t.tap('ArrowDown'); }
  else await t.tap('ArrowDown'); 
  await t.tap('Enter', 2.2);
  for (let i = 0; i < +down; i++) await t.tap('ArrowDown', 0.15);
  for (let i = 0; i < +level; i++) await t.tap('ArrowRight', 0.15);
  await t.run(1.2);
  await t.tap('Enter', 1.5); console.log(await t.get('game.state'), await t.get('song.id'), await t.get('song.difficulty'));
  await t.set('play.botplay', 1);
  for (const s of times.split(',')) { await t.until(`V('song.time').value>=${+s * 1000}`, 130); await t.shot('p' + String(s).padStart(6, '0'));
    console.log(s, await t.get('game.state'), 'score', await t.get('play.score'), 'combo', await t.get('play.combo'), 'miss', await t.get('play.misses'), 'hp', await t.get('play.health'), 'pos', await t.get('song.time'), JSON.stringify(await t.stats())); }
  await t.end(); })();
