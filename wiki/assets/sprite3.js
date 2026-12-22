/* Builds .sprite3 files: a zip with sprite.json and the pictures and sounds. No libraries needed. */
(function () {
  'use strict';
  function md5(bytes) {
    const K = new Int32Array(64), S = [7, 12, 17, 22, 5, 9, 14, 20, 4, 11, 16, 23, 6, 10, 15, 21]; for (let i = 0; i < 64; i++) K[i] = Math.floor(Math.abs(Math.sin(i + 1)) * 4294967296) | 0;
    const n = bytes.length, len = ((n + 8 >> 6) + 1) * 64, b = new Uint8Array(len); b.set(bytes); b[n] = 128; const v = new DataView(b.buffer); v.setUint32(len - 8, n << 3 >>> 0, true); v.setUint32(len - 4, Math.floor(n / 536870912), true);
    let a0 = 0x67452301, b0 = 0xefcdab89 | 0, c0 = 0x98badcfe | 0, d0 = 0x10325476; const M = new Int32Array(16);
    for (let o = 0; o < len; o += 64) { for (let i = 0; i < 16; i++) M[i] = v.getInt32(o + i * 4, true); let A = a0, B = b0, C = c0, D = d0;
      for (let i = 0; i < 64; i++) { let F, g; if (i < 16) { F = (B & C) | (~B & D); g = i; } else if (i < 32) { F = (D & B) | (~D & C); g = (5 * i + 1) % 16; } else if (i < 48) { F = B ^ C ^ D; g = (3 * i + 5) % 16; } else { F = C ^ (B | ~D); g = 7 * i % 16; }
        F = (F + A + K[i] + M[g]) | 0; A = D; D = C; C = B; const s = S[(i >> 4) * 4 + i % 4]; B = (B + (F << s | F >>> 32 - s)) | 0; }
      a0 = (a0 + A) | 0; b0 = (b0 + B) | 0; c0 = (c0 + C) | 0; d0 = (d0 + D) | 0; }
    const out = new DataView(new ArrayBuffer(16)); [a0, b0, c0, d0].forEach((x, i) => out.setInt32(i * 4, x, true)); return [...new Uint8Array(out.buffer)].map(x => x.toString(16).padStart(2, '0')).join('');
  }
  const T = new Uint32Array(256).map((_, n) => { for (let k = 0; k < 8; k++) n = n & 1 ? 0xEDB88320 ^ n >>> 1 : n >>> 1; return n; });
  const crc = b => { let c = -1; for (let i = 0; i < b.length; i++) c = T[(c ^ b[i]) & 255] ^ c >>> 8; return (c ^ -1) >>> 0; };
  function zip(files) { // [[name, Uint8Array]]
    const parts = [], dir = []; let at = 0; const enc = new TextEncoder();
    for (const [name, data] of files) { const n = enc.encode(name), c = crc(data); const h = (sig, extra) => { const v = new DataView(new ArrayBuffer(sig === 0x04034b50 ? 30 : 46)); let p = 0; const u16 = x => { v.setUint16(p, x, true); p += 2; }, u32 = x => { v.setUint32(p, x, true); p += 4; }; u32(sig); if (extra) u16(20); u16(20); u16(2048); u16(0); u16(0); u16(0x5821); u32(c); u32(data.length); u32(data.length); u16(n.length); u16(0); if (extra) { u16(0); u16(0); u16(0); u32(0); u32(at); } return new Uint8Array(v.buffer); };
      dir.push(h(0x02014b50, true), n); const l = h(0x04034b50, false); parts.push(l, n, data); at += l.length + n.length + data.length; }
    const size = dir.reduce((s, x) => s + x.length, 0); const e = new DataView(new ArrayBuffer(22)); e.setUint32(0, 0x06054b50, true); e.setUint16(8, files.length, true); e.setUint16(10, files.length, true); e.setUint32(12, size, true); e.setUint32(16, at, true);
    return new Blob([...parts, ...dir, new Uint8Array(e.buffer)], { type: 'application/x.scratch.sprite3' });
  }
  const fromTemplate = kind => JSON.parse(JSON.stringify(window.TEMPLATES[kind]));
  /* changes the values of a custom block, for example call(sprite, 'song', ['my-id', 'My Song', ...]) */
  function call(sprite, start, values) { for (const b of Object.values(sprite.blocks)) if (b.opcode === 'procedures_call' && b.mutation.proccode.startsWith(start + ' ')) { JSON.parse(b.mutation.argumentids).forEach((id, i) => { if (values[i] !== undefined && values[i] !== null) b.inputs[id] = [1, [10, String(values[i])]]; }); return true; } throw new Error('Block not found: ' + start); }
  function list(sprite, name, items) { for (const l of Object.values(sprite.lists)) if (l[0] === name) { l[1] = items; return; } throw new Error('List not found: ' + name); }
  const b64 = s => Uint8Array.from(atob(s), c => c.charCodeAt(0));
  function build(sprite, assets) { // assets: {md5ext: bytes}
    return zip([['sprite.json', new TextEncoder().encode(JSON.stringify(sprite))], ...Object.entries(assets)]);
  }
  function costume(assets, name, png, cx, cy) { const h = md5(png); assets[h + '.png'] = png; return { name, bitmapResolution: 2, dataFormat: 'png', assetId: h, md5ext: h + '.png', rotationCenterX: Math.round(cx * 100) / 100, rotationCenterY: Math.round(cy * 100) / 100 }; }
  /* A vector costume with a picture inside. Scratch shows it with every pixel of the original. k is how many stage units one pixel gets. */
  function vector(assets, name, png, w, h, k, cx, cy) {
    let bin = ''; for (let i = 0; i < png.length; i += 8192) bin += String.fromCharCode(...png.subarray(i, i + 8192)); const r = x => Math.round(x * 100) / 100, W = r(w * k), H = r(h * k);
    const bytes = new TextEncoder().encode(`<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}"><image width="${W}" height="${H}" xlink:href="data:image/png;base64,${btoa(bin)}"/></svg>`);
    const m = md5(bytes); assets[m + '.svg'] = bytes; return { name, bitmapResolution: 1, dataFormat: 'svg', assetId: m, md5ext: m + '.svg', rotationCenterX: r(cx * k), rotationCenterY: r(cy * k) }; }
  function sound(assets, name, s) { const h = md5(s.bytes); assets[`${h}.${s.ext}`] = s.bytes; return { name, assetId: h, dataFormat: s.ext, format: '', rate: s.rate, sampleCount: s.count, md5ext: `${h}.${s.ext}` }; }
  /* MP3 and WAV stay as they are when they are small enough. Everything else becomes a mono WAV below 10 MB, the limit of Scratch. */
  async function audio(file) {
    const raw = new Uint8Array(await file.arrayBuffer()); const AC = window.AudioContext || window.webkitAudioContext; const ac = new AC(); let buf; try { buf = await ac.decodeAudioData(raw.slice().buffer); } catch (e) { throw new Error('This browser can not read ' + file.name + '.'); } finally { ac.close(); }
    const ext = (/\.(\w+)$/.exec(file.name) || [])[1] || ''; const LIMIT = 9.9e6;
    if (/^(mp3|wav)$/i.test(ext) && raw.length < LIMIT) return { bytes: raw, ext: ext.toLowerCase(), rate: buf.sampleRate, count: buf.length, duration: buf.duration };
    const rate = [44100, 32000, 24000, 22050, 16000, 11025, 8000].find(r => r * 2 * buf.duration < LIMIT); if (!rate) throw new Error(file.name + ' is too long for Scratch.');
    const off = new OfflineAudioContext(1, Math.ceil(buf.duration * rate), rate); const src = off.createBufferSource(); src.buffer = buf; src.connect(off.destination); src.start(); const d = (await off.startRendering()).getChannelData(0);
    const v = new DataView(new ArrayBuffer(44 + d.length * 2)); const str = (p, s) => [...s].forEach((c, i) => v.setUint8(p + i, c.charCodeAt(0))); str(0, 'RIFF'); v.setUint32(4, 36 + d.length * 2, true); str(8, 'WAVEfmt '); v.setUint32(16, 16, true); v.setUint16(20, 1, true); v.setUint16(22, 1, true); v.setUint32(24, rate, true); v.setUint32(28, rate * 2, true); v.setUint16(32, 2, true); v.setUint16(34, 16, true); str(36, 'data'); v.setUint32(40, d.length * 2, true);
    for (let i = 0; i < d.length; i++) v.setInt16(44 + i * 2, Math.max(-1, Math.min(1, d[i])) * 32767, true);
    return { bytes: new Uint8Array(v.buffer), ext: 'wav', rate, count: d.length, duration: buf.duration };
  }
  function save(blob, name) { const a = document.createElement('a'); a.href = URL.createObjectURL(blob); a.download = name; document.body.append(a); a.click(); setTimeout(() => { URL.revokeObjectURL(a.href); a.remove(); }, 5000); }
  window.Sprite3 = { md5, zip, fromTemplate, call, list, build, costume, vector, sound, audio, save, b64 };
})();
