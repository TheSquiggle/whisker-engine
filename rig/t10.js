// wiki test: the sprites made by the Song Maker and Character Maker are imported and played
const { start } = require('./rig.js'); const G = require('./go.js'); const fs = require('fs');
(async () => { const t = await start(process.argv[2], { fps: 30, big: true, wide: true, out: '/tmp/made/shots' }); const b = f => fs.readFileSync('/tmp/made/' + f).toString('base64');
  await t.pg.evaluate(async l => { vm.stopAll(); for (const s of l) await vm.addSprite(Uint8Array.from(atob(s), c => c.charCodeAt(0)).buffer); vm.greenFlag(); }, [b('song.sprite3'), b('char.sprite3')]);
  await t.run(1); console.log(JSON.stringify(await t.list(null, 'songs.id')), JSON.stringify(await t.list(null, 'characters.id')));
  await G.toFreeplay(t); await t.tap('ArrowUp', 1.4); await t.shot('menu'); await t.tap('Enter', 1.5); await t.until("V('song.running').value==1", 8); console.log('started', await t.get('song.id'), await t.get('game.state'));
  await t.set('play.botplay', 1); await G.at(t, 9); await t.shot('a'); await G.at(t, 14); await t.shot('b'); console.log(await t.get('play.score'), await t.get('play.misses'), JSON.stringify(await t.list(null, 'role.id')), JSON.stringify(await t.stats())); await t.end(); })();
