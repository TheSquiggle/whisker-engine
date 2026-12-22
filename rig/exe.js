// makes the game folder without a browser. args: file.sb3 outdir
global.window = global; const fs = require('fs'), path = require('path'); require('../wiki/assets/exe.js');
(async () => { const [f, out] = process.argv.slice(2); const p = await Exe.read(new Uint8Array(fs.readFileSync(f))); console.time('organize'); const r = Exe.organize(p); console.timeEnd('organize');
  let n = 0; for (const [q, c] of r.files) { const d = path.join(out, q); fs.mkdirSync(path.dirname(d), { recursive: true }); if (!q.endsWith('/')) fs.writeFileSync(d, c); n += c.length; } delete r.files; console.log(JSON.stringify(r), (n / 1e6).toFixed(1) + ' MB'); })();
