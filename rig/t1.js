const { start } = require('./rig.js');
(async () => { const t = await start(process.argv[2] || '/tmp/a.sb3', { out: '/tmp/shots' });
  const S = async n => { await t.shot(n); console.log(n, await t.get('game.state'), JSON.stringify(await t.stats())); };
  await t.run(3); await S('01title'); await t.run(4); await S('02title'); await t.tap('Enter', 0.5); await S('03title'); await t.tap('Enter', 2.5); await S('04main');
  await t.tap('ArrowDown', 0.5); await S('05main2'); await t.tap('ArrowUp', 0.4); await t.tap('Enter', 2.5); await S('06story'); await t.tap('ArrowDown', 0.6); await S('07story2'); await t.tap('x', 1.5); await S('08main');
  await t.tap('ArrowDown', 0.4); await t.tap('Enter', 2.5); await S('09free'); await t.tap('ArrowDown', 0.4); await t.tap('ArrowDown', 0.4); await S('10free2');
  await t.tap('x', 1.5); await t.tap('ArrowDown', 0.4); await t.tap('Enter', 2.5); await S('11opt'); await t.tap('x', 1.5); await t.tap('ArrowDown', 0.4); await t.tap('Enter', 2.5); await S('12cred'); await t.tap('x', 1.5);
  await t.tap('7', 2); await S('13edit'); await t.end();
})();
