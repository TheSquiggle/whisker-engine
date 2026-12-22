const { start } = require('./rig.js'); const G = require('./go.js'); const mode = process.argv[2];
(async () => { const t = await start('/tmp/b.sb3', { fps: 30, out: '/tmp/e' + mode }); await t.run(1.5); await t.tap('Enter', 0.5); await t.tap('Enter', 2.2); await t.tap('7', 2);
  const mouse = (x, y, d) => t.pg.evaluate(([x, y, d]) => vm.postIOData('mouse', { x: x + 240, y: 180 - y, canvasWidth: 480, canvasHeight: 360, isDown: d }), [x, y, d]);
  if (mode == 'char') { await t.tap('Enter', 2.2); await t.shot('1'); console.log(await t.get('edit.id'), await t.get('game.state'));
    for (let i = 0; i < 4; i++) await t.tap('s', .1); await t.tap('ArrowRight', .1); await t.tap('ArrowRight', .1); await t.tap('ArrowUp', .1); await t.tap('m', .1); await t.tap('l', .3); await t.shot('2');
    await mouse(60, 0, true); await t.run(.1); await mouse(80, 20, true); await t.run(.1); await mouse(80, 20, false); await t.run(.1); await t.shot('3');
    await t.tap('o', .1); await t.tap('o', .2); await t.tap('ArrowUp', .2); await t.shot('4cam'); const id = await t.get('edit.id'); await t.tap('e', .5); await t.shot('5next'); await t.tap('e', .5); await t.shot('6next'); 
    console.log(JSON.stringify(await t.list('Characters//' + id, 'animations')), JSON.stringify(await t.list('Characters//' + id, 'placement'))); await t.tap('x', 2); await t.shot('7'); }
  else { await t.tap('ArrowDown'); await t.tap('Enter', 2.2); await t.shot('1'); console.log(await t.get('song.id'), await t.get('game.state')); await t.tap('n', .3); await t.tap('g', .2); await t.tap('g', .3); await t.shot('2'); for (let i = 0; i < 4; i++) await t.tap('ArrowRight', .1); await t.shot('3');
    for (const [x, y] of [[-90, 60], [40, -30]]) { await mouse(x, y, true); await t.run(.1); await mouse(x, y, false); await t.run(.2); } await t.shot('4'); await mouse(-60, 20, true); await t.run(.1); await mouse(-60, -40, true); await t.run(.1); await mouse(-60, -40, false); await t.run(.2); await t.shot('5hold');
    await t.tap('c', .1); await mouse(20, 90, true); await t.run(.1); await mouse(20, 90, false); await t.run(.2); await t.shot('6hurt'); await t.tap(' ', 3); await t.shot('7playing'); console.log(JSON.stringify(await t.stats()));
    await t.tap('Enter', 2.5); await t.shot('8test'); console.log(await t.get('game.state'), await t.get('song.id'), await t.get('song.time')); await t.tap('p', .3); await t.shot('8pause'); for (let i = 0; i < 4; i++) await t.tap('ArrowDown', .1); await t.tap('Enter', 2.2); await t.shot('9back'); console.log(await t.get('game.state')); 
    await t.tap('x', 2); console.log(await t.get('game.state'), (await t.list('Songs//Bopeebo', 'chart.3')).slice(0, 14).join(' / '), '|', (await t.list('Songs//Bopeebo', 'events')).slice(0, 5).join(' / ')); }
  await t.end(); })();
