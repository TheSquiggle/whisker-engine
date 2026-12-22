// story week with a simulated player, then options: downscroll + middlescroll + everything visual, then a song
const { start } = require('./rig.js'); const G = require('./go.js');
const mode = process.argv[2];
(async () => { const t = await start('/tmp/b.sb3', { fps: 30, out: '/tmp/m' + mode }); const st = async m => console.log(mode, m, await t.get('game.state'), await t.get('song.id'), 'score', Math.round(await t.get('play.score')), 'miss', await t.get('play.misses'), 'acc', await t.get('play.accuracy'), 'story', await t.get('story.score'), JSON.stringify(await t.stats()));
  await t.run(1.5); await t.tap('Enter', 0.5); await t.tap('Enter', 2.2);
  if (mode == 'story') { await G.human(t, 0); await t.tap('Enter', 2.2); await t.tap('ArrowDown'); await t.tap('Enter', 0.4); await t.shot('0confirm'); await t.run(2.5);
    for (const s of ['bopeebo', 'fresh', 'dadbattle']) { await t.until(`V('song.id').value=='${s}' && V('song.time').value>8000`, 200); await st(s); await t.shot(s); }
    await t.until(`V('game.state').value=='results'`, 120); await t.run(3); await st('results'); await t.shot('results'); await t.tap('Enter', 2.5); await st('back'); await t.shot('zback'); }
  if (mode == 'opts') { await t.tap('ArrowDown'); await t.tap('ArrowDown'); await t.tap('Enter', 2.2); await t.tap('Enter', .4);
    await t.shot('0game'); await t.tap('ArrowDown'); await t.tap('Enter'); await t.tap('ArrowDown'); await t.tap('Enter'); await t.shot('0game2'); await t.tap('x');
    await t.tap('ArrowDown'); await t.tap('Enter'); await t.tap('Enter', .4); await t.shot('1key'); await t.tap('q', .4); await t.shot('1key2'); await t.tap('x');
    await t.tap('ArrowDown'); await t.tap('Enter', .4); for (let i = 0; i < 12; i++) { if (![4, 5, 10, 11].includes(i)) await t.tap('ArrowRight', .1); if (i == 7) for (let j = 0; j < 5; j++) await t.tap('ArrowRight', .1); await t.tap('ArrowDown', .1); } await t.shot('2vis'); await t.tap('x', .5);
    console.log(JSON.stringify(await t.list(null, 'options.value')), JSON.stringify(await t.list(null, 'binds')));
    await t.tap('x', 2); await st('main'); await t.tap('ArrowUp'); await t.tap('Enter', 2.2); await G.play(t, 1, 1); await t.set('play.botplay', 0); await G.human(t, 20); await G.at(t, 5.2); await t.shot('3play'); await G.at(t, 10.6); await t.shot('3play2'); await G.at(t, 16.4); await t.shot('3play3'); await st('x'); await t.tap('p', .4); await t.shot('3play4'); }
  await t.end(); })();
