const { chromium } = require(process.env.PLAYWRIGHT || 'playwright'); const fs = require('fs');
(async () => { const b = await chromium.launch({ executablePath: process.env.CHROME || '/usr/bin/google-chrome' }); const p = await b.newPage(); const f = process.argv.slice(2);
 for (const x of f) console.log(x.split('/').pop(), await p.evaluate(async s => { const a = Uint8Array.from(atob(s), c => c.charCodeAt(0)); const ac = new OfflineAudioContext(1, 1, 48000); const d = await ac.decodeAudioData(a.buffer); const c = d.getChannelData(0); let i = 0; while (Math.abs(c[i]) < .05) i++; return [d.duration, i / 48000 * 1000]; }, fs.readFileSync(x).toString('base64')));
 await b.close(); })();
