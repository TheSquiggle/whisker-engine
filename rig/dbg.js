const { start } = require('./rig.js');
(async () => { const t = await start(process.argv[2], {}); for (let i = 0; i < 6; i++) { await t.run(0.7); console.log(await t.get('menu.beat'), await t.get('title.seen'), JSON.stringify(await t.list(null, 'text.string')), await t.get('engine.last_timer'), await t.get('game.locked'), (await t.list(null, 'glyph.x')).length); } await t.end(); })();
