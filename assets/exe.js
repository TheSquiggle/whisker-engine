/* Turns a Scratch project into a folder for the native player, sorted like a Friday Night Funkin' mod.
   Exe.read(bytes)              -> {targets, monitors, assets}
   Exe.organize(project, opts)  -> {files: [[path, bytes or text]], config, songs, characters, ...}
   Exe.mod(project, names, id)  -> the chosen sprites as a mod folder
   Exe.zip(files)               -> a compressed zip */
(function () {
  'use strict';
  const enc = new TextEncoder(), dec = new TextDecoder();

  /* ------------------------------------------------ zip */
  const pipe = async (bytes, stream) => new Uint8Array(await new Response(new Blob([bytes]).stream().pipeThrough(stream)).arrayBuffer());
  async function unzip(bytes) {
    const v = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength); let e = bytes.length - 22; while (e >= 0 && v.getUint32(e, true) !== 0x06054b50) e--; if (e < 0) throw new Error('This is not a Scratch file (.sb3, .sprite3).');
    const n = v.getUint16(e + 10, true); let p = v.getUint32(e + 16, true); const out = {}, jobs = [];
    for (let i = 0; i < n; i++) {
      const how = v.getUint16(p + 10, true), size = v.getUint32(p + 20, true), nl = v.getUint16(p + 28, true), xl = v.getUint16(p + 30, true), cl = v.getUint16(p + 32, true), at = v.getUint32(p + 42, true); const name = dec.decode(bytes.subarray(p + 46, p + 46 + nl)); p += 46 + nl + xl + cl; if (name.endsWith('/')) continue;
      const from = at + 30 + v.getUint16(at + 26, true) + v.getUint16(at + 28, true), raw = bytes.subarray(from, from + size), key = name.split('/').pop();
      jobs.push(how === 0 ? Promise.resolve(out[key] = raw) : pipe(raw, new DecompressionStream('deflate-raw')).then(d => { out[key] = d; }));
    }
    await Promise.all(jobs); return out;
  }
  const T = new Uint32Array(256).map((_, n) => { for (let k = 0; k < 8; k++) n = n & 1 ? 0xEDB88320 ^ n >>> 1 : n >>> 1; return n; });
  const crc = b => { let c = -1; for (let i = 0; i < b.length; i++) c = T[(c ^ b[i]) & 255] ^ c >>> 8; return (c ^ -1) >>> 0; };
  async function zip(files, step) {
    const parts = [], dir = []; let at = 0, k = 0; const t = new Date(), day = t.getFullYear() - 1980 << 9 | t.getMonth() + 1 << 5 | t.getDate(), time = t.getHours() << 11 | t.getMinutes() << 5 | t.getSeconds() >> 1;
    for (const [name, content, mode] of files) {
      const data = typeof content === 'string' ? enc.encode(content) : content || new Uint8Array(0), n = enc.encode(name), c = crc(data); let body = data, how = 0;
      if (data.length > 100 && !/\.(mp3|ogg|png|jpe?g)$/i.test(name)) { const d = await pipe(data, new CompressionStream('deflate-raw')); if (d.length < data.length) { body = d; how = 8; } }
      const head = central => { const v = new DataView(new ArrayBuffer(central ? 46 : 30)); let p = 0; const u16 = x => { v.setUint16(p, x, true); p += 2; }, u32 = x => { v.setUint32(p, x, true); p += 4; }; u32(central ? 0x02014b50 : 0x04034b50); if (central) u16(0x031e); u16(20); u16(2048); u16(how); u16(time); u16(day); u32(c); u32(body.length); u32(data.length); u16(n.length); u16(0); if (central) { u16(0); u16(0); u16(0); u32(((mode || (name.endsWith('/') ? 0o40755 : 0o100644)) << 16) >>> 0); u32(at); } return new Uint8Array(v.buffer); };
      dir.push(head(true), n); const l = head(false); parts.push(l, n, body); at += l.length + n.length + body.length; if (step && ++k % 100 === 0) await step(k / files.length);
    }
    const size = dir.reduce((s, x) => s + x.length, 0), e = new DataView(new ArrayBuffer(22)); e.setUint32(0, 0x06054b50, true); e.setUint16(8, files.length, true); e.setUint16(10, files.length, true); e.setUint32(12, size, true); e.setUint32(16, at, true);
    return new Blob([...parts, ...dir, new Uint8Array(e.buffer)], { type: 'application/zip' });
  }

  async function read(bytes) {
    const assets = await unzip(bytes); const j = assets['project.json'] || assets['sprite.json']; if (!j) throw new Error('There is no project inside this file.');
    const p = JSON.parse(dec.decode(j)); if (assets['sprite.json'] && !p.targets) return { targets: [p], monitors: [], assets, single: true };
    if (!p.targets) throw new Error('This is a project of an old Scratch version. Open it in Scratch 3 and save it again.');
    let tw = null; for (const t of p.targets) for (const c of Object.values(t.comments || {})) for (const l of String(c.text).split('\n')) { const i = l.indexOf('_twconfig_'); if (i >= 0) try { tw = JSON.parse(l.slice(0, i)); } catch (e) { /* a normal comment */ } }
    return { targets: p.targets, monitors: p.monitors || [], assets, tw };
  }

  /* ------------------------------------------------ names */
  const SIGNS = { '?': 'question', '/': 'slash', '\\': 'backslash', ':': 'colon', '*': 'star', '"': 'quote', '<': 'less', '>': 'more', '|': 'bar', '.': 'dot' };
  const clean = s => { let r = String(s).replace(/[\u0000-\u001f]/g, ' '); if (r.length < 5) r = r.replace(/^(\w+):(.+)$/, '$1 $2').replace(/(^| )([a-z])$/, (m, p, c) => p ? ' small ' + c : m).replace(/[?\\/:*"<>|]/g, c => ' ' + SIGNS[c]); r = r.replace(/[?\\/:*"<>|]/g, ' ').replace(/\s+/g, ' ').trim(); if (/^\.+$/.test(r)) r = 'dot'; r = r.replace(/ \.$/, ' dot').replace(/[. ]+$/, ''); if (/^(con|prn|aux|nul|com\d|lpt\d)(\..*)?$/i.test(r)) r += '_'; return r.slice(0, 80).trim() || 'empty'; };
  class Folder {
    constructor() { this.files = []; this.used = new Set(); this.made = {}; this.shared = new Set(); }
    add(path, content, mode) { const m = /^(.*?)(\.[a-z0-9]{1,5})?$/i.exec(path); let p = path, n = 2; while (this.used.has(p.toLowerCase())) p = `${m[1]} (${n++})${m[2] || ''}`; this.used.add(p.toLowerCase()); this.files.push([p, content, mode]); return p; }
    /* the same picture of one sprite is written only once */
    asset(dir, name, id, bytes) { const k = dir + '|' + id; if (this.made[k]) return this.made[k]; return this.made[k] = this.add(`${dir}/${clean(name)}.${id.split('.').pop()}`, bytes); }
  }
  const md5ext = c => c.md5ext || `${c.assetId}.${c.dataFormat}`;

  /* ------------------------------------------------ pictures */
  function box(bytes) {
    if (bytes[0] === 0x89) { const v = new DataView(bytes.buffer, bytes.byteOffset); return { w: v.getUint32(16), h: v.getUint32(20), x: 0, y: 0 }; }
    if (bytes[0] === 0xff) { let p = 2; const v = new DataView(bytes.buffer, bytes.byteOffset); while (p < bytes.length - 9) { const m = bytes[p + 1]; if (m >= 0xc0 && m <= 0xcf && m !== 0xc4 && m !== 0xc8 && m !== 0xcc) return { w: v.getUint16(p + 7), h: v.getUint16(p + 5), x: 0, y: 0 }; p += 2 + v.getUint16(p + 2); } return null; }
    if (bytes[0] === 0x47) { const v = new DataView(bytes.buffer, bytes.byteOffset); return { w: v.getUint16(6, true), h: v.getUint16(8, true), x: 0, y: 0 }; }
    const t = dec.decode(bytes.subarray(0, 6000)), m = /<(?:\w+:)?svg\b[^>]*>/.exec(t); if (!m) return null; const g = k => (new RegExp(`\\s${k}\\s*=\\s*["']([^"']*)`).exec(m[0]) || [])[1];
    const b = (g('viewBox') || '').split(/[\s,]+/).filter(Boolean).map(Number); if (b.length === 4 && b[2] > 0 && b[3] > 0) return { x: b[0], y: b[1], w: b[2], h: b[3], svg: true }; return { x: 0, y: 0, w: parseFloat(g('width')) || 0, h: parseFloat(g('height')) || 0, svg: true };
  }
  const r4 = x => Math.round(x * 1e4) / 1e4;
  /* centre and size of a costume in Scratch units */
  function place(c, bytes) { const b = bytes && box(bytes), k = b && b.svg ? 1 : c.bitmapResolution || 1; const x = b ? b.x : 0, y = b ? b.y : 0; return { center: [r4(((c.rotationCenterX || 0)) / k - x), r4((c.rotationCenterY || 0) / k - y)], size: b ? [r4(b.w / k), r4(b.h / k)] : [0, 0] }; }

  /* ------------------------------------------------ what kind of sprite is this? */
  const KINDS = { song: 'song %s', character: 'character %s | bar color %s', week: 'week %s', stage: 'stage %s' };
  const isKind = (k, code) => k === 'character' ? code.startsWith(KINDS[k]) : code === KINDS[k];
  /* what the engine takes when a line of the list "settings" is missing */
  const USUAL = {
    song: id => ({ title: id, artist: '', bpm: '100', length: '60', player: 'bf', opponent: 'dad', girlfriend: '-', stage: 'mainStage', difficulties: 'normal', speeds: '1.5', color: '130' }),
    week: id => ({ title: id, songs: '', characters: '- - -', order: '50', story: 'yes' })
  };
  const next = function* (blocks, id) { while (id && blocks[id]) { yield blocks[id]; id = blocks[id].next; } };
  const args = b => JSON.parse(b.mutation.argumentids).map(i => { const v = b.inputs[i]; return v && Array.isArray(v[1]) && v[1][0] >= 4 && v[1][0] <= 10 && v[0] === 1 ? v[1][1] : null; });
  const defs = blocks => { const d = {}; for (const b of Object.values(blocks)) if (b.opcode === 'procedures_definition') { const p = blocks[b.inputs.custom_block[1]]; if (p) d[p.mutation.proccode] = b; } return d; };
  /* The list "settings" as an object. null when it has a line the engine does not know, so nothing gets lost. */
  function settings(t, k, id) { const o = USUAL[k](id), seen = new Set(); for (const l of content(t, 'settings')) { const m = /^(\S+) ?(.*)$/.exec(String(l)); if (!m || !(m[1] in o) || seen.has(m[1])) return null; seen.add(m[1]); o[m[1]] = m[2]; } return o; }
  /* The lists "spots" and "pictures" of a stage as an object */
  function whereabouts(t) {
    const o = { zoom: '1', who: {}, pictures: [] };
    for (const l of content(t, 'spots')) { const p = String(l).split(' '); if (p[0] === 'zoom' && p.length === 2) o.zoom = p[1]; else if (/^(player|opponent|girlfriend)$/.test(p[0]) && p.length === 5 && !o.who[p[0]]) o.who[p[0]] = p.slice(1); else return null; }
    for (const l of content(t, 'pictures')) { const m = /^(\S+) (\S+) (\S+) (\S+) (back|middle|front) (\S+) (\S+) (\S+) (.+)$/.exec(String(l)); if (!m) return null; o.pictures.push(m.slice(1)); }
    return o;
  }
  /* {kind, id, v} or null when the sprite is something else. v holds its values. */
  function kind(t) {
    if (t.isStage) return null; const d = defs(t.blocks);
    for (const k in KINDS) {
      if (!Object.keys(d).some(c => isKind(k, c))) continue; let row = null;
      for (const b of Object.values(t.blocks)) if (b.topLevel && b.opcode === 'event_whenbroadcastreceived' && b.fields.BROADCAST_OPTION[0].toLowerCase() === 'mods: setup') { const l = [...next(t.blocks, b.next)]; if (l.some(x => x.opcode === 'procedures_call' && isKind(k, x.mutation.proccode))) row = l; }
      if (!row || row.length !== 1) return null; const v = args(row[0]).map(x => x === null ? null : String(x)), id = v[0]; if (v.includes(null) || !id || id !== clean(id)) return null;
      const values = k === 'character' ? v : k === 'stage' ? whereabouts(t) : settings(t, k, id); return values ? { kind: k, id, v: values } : null;
    }
    return null;
  }
  /* The code as text without ids and without the values of the setup, to find sprites with the same code. */
  function shape(t, info) {
    const names = {}; for (const g of [t.variables, t.lists]) for (const [id, v] of Object.entries(g || {})) names[id] = 'local ' + v[0]; const b = t.blocks;
    const val = o => { if (typeof o === 'string') return b[o] ? walk(o) : names[o] || o; if (Array.isArray(o)) return o.map(val); return o; };
    const walk = id => { const out = []; while (id && b[id]) { const x = b[id]; if (Array.isArray(x)) { out.push(val(x)); break; } const m = x.mutation, skip = m && x.opcode === 'procedures_call' && isKind(info.kind, m.proccode);
      out.push([x.opcode, skip ? m.proccode : Object.keys(x.inputs).sort().map(k => [k, val(x.inputs[k])]), Object.keys(x.fields).sort().map(k => [k, val(x.fields[k])]), m ? [m.proccode, m.argumentnames, String(m.warp)] : 0]); id = x.next; } return out; };
    return JSON.stringify([Object.keys(b).filter(k => b[k].topLevel).map(k => JSON.stringify(walk(k))).sort(), Object.values(t.variables).map(v => v).sort(), Object.values(t.lists).filter(l => !CONTENT[info.kind].test(l[0])).sort()]);
  }
  const CONTENT = { song: /^(chart\.[1-4]|events|settings)$/, character: /^(animations|placement)$/, stage: /^(spots|pictures)$/, week: /^settings$/ };

  /* ------------------------------------------------ JSON that people like to read */
  const J = JSON.stringify;
  const pretty = (o, wide = 150, pad = '') => { const s = J(o); if (o === null || typeof o !== 'object' || (s.length + pad.length <= wide && !/^\{"(sprites|animations)/.test(s))) return s === undefined ? 'null' : s.replace(/^\[|^\{/, m => m); const p = pad + '  '; if (Array.isArray(o)) return o.length ? '[\n' + o.map(x => p + pretty(x, wide, p)).join(',\n') + '\n' + pad + ']' : '[]'; const e = Object.entries(o).filter(x => x[1] !== undefined); return '{\n' + e.map(([k, v]) => `${p}${J(k)}: ${pretty(v, wide, p)}`).join(',\n') + '\n' + pad + '}'; };
  const num = s => { const n = Number(s); return s !== '' && String(n) === String(s) ? n : s; };

  /* ------------------------------------------------ sprites */
  function sprite(F, t, assets, dirs, opt = {}) {
    const o = { name: t.name }; if (t.isStage) o.isStage = true;
    for (const [k, d] of [['x', 0], ['y', 0], ['size', 100], ['direction', 90], ['visible', true], ['draggable', false], ['rotationStyle', 'all around'], ['volume', 100], ['currentCostume', 0], ['tempo', 60]]) if (t[k] !== undefined && t[k] !== d) o[k] = t[k];
    o.costumes = (opt.costumes || t.costumes).map(c => { const b = assets[md5ext(c)], p = place(c, b); return { name: c.name, file: F.asset(F.shared.has(md5ext(c)) ? 'images/engine' : dirs.images, c.name, md5ext(c), b || new Uint8Array(0)), center: p.center, size: p.size }; });
    o.sounds = (opt.sounds || t.sounds).map(c => { const b = assets[md5ext(c)] || new Uint8Array(0); return { name: c.name, file: F.asset(dirs.sounds(c, b), c.name, md5ext(c), b) }; });
    o.variables = t.variables; o.lists = {};
    for (const [id, l] of Object.entries(t.lists || {})) { if (opt.skip && opt.skip.test(l[0])) continue; const items = l[1]; const file = items.length > 40 && items.every(x => typeof x !== 'object' && !/[\r\n]/.test(String(x))) ? F.add(`${dirs.data}/${clean(l[0])}.txt`, items.map(x => x + '\n').join('')) : null; o.lists[id] = [l[0], file ? { file } : items]; }
    if (t.broadcasts && Object.keys(t.broadcasts).length) o.broadcasts = t.broadcasts; const e = Object.entries(t.blocks);
    const head = pretty(o, 200); return head.replace(/\s*\}$/, '') + ',\n  "blocks": {' + (e.length ? '\n' : '') + e.map(([k, b]) => { const c = { ...b }; delete c.comment; if (!c.topLevel) { delete c.x; delete c.y; } return `    ${J(k)}: ${J(c)}`; }).join(',\n') + (e.length ? '\n  ' : '') + '}\n}\n';
  }
  /* where the files of a normal sprite go */
  function dirs(t) {
    const p = t.name.split('//').map(clean), name = p[p.length - 1], first = p.length > 1 ? p[0] : ''; let i;
    if (t.isStage) i = 'images/backdrops'; else if (first === 'Gameplay') i = /^(Notes|Strums|Splashes)$/.test(name) ? `images/notes/${name}` : `images/ui/${name}`; else if (first === 'Menus') i = `images/menus/${name}`; else if (first === 'Engine') i = name === 'Text' ? 'images/fonts/Menu letters' : name === 'Paint' ? 'images/menus/Shared' : `images/engine/${name}`; else i = `images/${p.join('/')}`; if (t.name === 'Gameplay//Song Card') i = 'images/fonts/Song card letters';
    const own = i, music = first === 'Engine' && /music/i.test(name); return { images: own, data: `scripts/data/${p.join('/')}`, sounds: (c, b) => music || b.length > 6e5 ? 'music' : first === 'Engine' || t.isStage ? 'sounds' : `sounds/${name}`, code: t.isStage ? 'scripts/Stage.json' : `scripts/${p.join('/')}.json` };
  }

  /* ------------------------------------------------ songs, characters, stages, weeks */
  const color = h => { const m = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(h); return m ? m.slice(1).map(x => parseInt(x, 16)) : null; };
  const content = (t, n) => (Object.values(t.lists).find(l => l[0] === n) || [0, []])[1];
  function chart(lines, bpm) { // back into the format of Psych Engine, only when nothing gets lost
    const beat = 60000 / (bpm > 0 ? bpm : 100), sec = []; for (const l of lines) { const m = /^(-?[\d.]+) ([1-8])(?: ([\d.]+)(?: (\S+))?)?$/.exec(l); if (!m) return null; const t = Number(m[1]), n = [t, m[2] > 4 ? m[2] - 5 : m[2] - 1 + 4, Number(m[3] || 0), m[4] || ''];
      const back = `${t} ${m[2]}` + (n[2] > 0 || n[3] ? ` ${n[2]}` : '') + (n[3] ? ` ${n[3]}` : ''); if (back !== l || Math.round(t * 100) / 100 !== t || Math.round(n[2] * 100) / 100 !== n[2]) return null; const s = Math.max(0, Math.floor(t / beat / 4 + 1e-6)); if (s > 5000) return null; while (sec.length <= s) sec.push([]); if (!n[3]) n.pop(); sec[s].push(n); }
    const flat = sec.flat(); for (let i = 1; i < flat.length; i++) if (flat[i][0] < flat[i - 1][0]) return null; return sec;
  }
  function events(lines) { const out = []; let last = -1; for (const l of lines) { const p = String(l).split(' '), t = Number(p[0]); if (!p[1] || p.includes('') || String(t) !== p[0] || Math.round(t * 100) / 100 !== t || t < last) return null; if (t === last) out[out.length - 1][1].push(p.slice(1)); else out.push([t, [p.slice(1)]]); last = t; } return out; }
  const write = {
    song(F, t, a, k) {
      const id = k.id, v = k.v, dir = `data/${id}`, gf = v.girlfriend === '-' ? '' : v.girlfriend; const names = v.difficulties.split(' ').filter(Boolean), speeds = v.speeds.split(' ').filter(Boolean);
      F.add(`${dir}/meta.json`, pretty({ name: v.title, artist: v.artist, bpm: num(v.bpm), length: num(v.length), difficulties: names, speeds: speeds.map(num), player: v.player, opponent: v.opponent, girlfriend: gf, stage: v.stage, color: num(v.color), sprite: t.name }, 80) + '\n');
      names.slice(0, 4).forEach((n, i) => { const lines = content(t, 'chart.' + (i + 1)).map(String), s = chart(lines, +v.bpm), file = `${dir}/${id}${n === 'normal' ? '' : '-' + n}`; if (!s) { F.add(file + '.txt', lines.map(l => l + '\n').join('')); return; }
        F.add(file + '.json', `{"song": {\n  "song": ${J(v.title)}, "bpm": ${J(num(v.bpm))}, "speed": ${J(num(speeds[i] || speeds[0] || '1.5'))}, "needsVoices": true, "player1": ${J(v.player)}, "player2": ${J(v.opponent)}, "gfVersion": ${J(gf)}, "stage": ${J(v.stage)}, "format": "afterbeat",\n  "notes": [\n${s.map(x => `    {"sectionNotes": ${J(x)}, "sectionBeats": 4, "mustHitSection": true}`).join(',\n')}\n  ],\n  "events": []\n}}\n`); });
      const ev = content(t, 'events').map(String), e = events(ev); if (e) F.add(`${dir}/events.json`, `{"format": "afterbeat", "events": [\n${e.map(x => '  ' + J(x)).join(',\n')}\n]}\n`); else F.add(`${dir}/events.txt`, ev.map(l => l + '\n').join(''));
      for (const s of t.sounds) if (/^(Inst|Voices|Voices-Opponent)$/.test(s.name)) F.asset(`songs/${id}`, s.name, md5ext(s), a[md5ext(s)] || new Uint8Array(0));
    },
    character(F, t, a, k) {
      const id = k.id, v = k.v, sets = {}; for (const l of content(t, 'animations')) { const p = String(l).split(/ +/); sets[p[0]] = p; } const anims = [], icons = []; let cur = null;
      for (const c of t.costumes) { const m = /^(.*) (\d+)$/.exec(c.name), n = m ? m[1] : c.name, ic = n === 'icon', b = a[md5ext(c)] || new Uint8Array(0), p = place(c, b); const file = F.asset(ic ? 'images/icons' : `images/characters/${id}`, ic ? `icon-${id}${m && m[2] !== '1' ? ' ' + m[2] : ''}` : c.name, md5ext(c), b), e = [file.replace(ic ? /^images\// : /^images\/characters\/[^/]*\//, ''), ...p.center, ...p.size];
        if (ic) { icons.push(e); continue; } if (!cur || cur.anim !== n) { const s = sets[n] || [n, 24, 'once', 0, 0]; cur = { anim: n, name: n, fps: num(s[1]), loop: s[2] === 'loop', offsets: [Number(s[3]) || 0, Number(s[4]) || 0], indices: [], frames: [] }; anims.push(cur); } cur.frames.push(e); }
      const s = num(v[3]); F.add(`characters/${id}.json`, pretty({ image: `characters/${id}`, scale: 1, sing_duration: typeof s === 'number' ? s / 2 : 4, healthicon: id, healthbar_colors: color(v[1]) || [161, 161, 161], bar_color: v[1], flip_x: v[2] === 'left', looks_to: v[2], sing_steps: s, dance_every: num(v[4]), on_speakers: v[5] === 'yes', placement: content(t, 'placement').map(Number), sprite: t.name, icons, animations: anims }, 170) + '\n');
    },
    stage(F, t, a, k) {
      const id = k.id, o = { format: 'afterbeat', zoom: num(k.v.zoom), sprite: t.name }, pictures = {}; for (const [w, v] of Object.entries(k.v.who)) o[w] = { x: num(v[0]), y: num(v[1]), camera: [num(v[2]), num(v[3])] };
      const objects = k.v.pictures.map(v => ({ picture: v[8], x: num(v[0]), y: num(v[1]), scroll: num(v[2]), size: num(v[3]), layer: v[4], ...(v[5] === '0' && v[6] === '0' && v[7] === '0' ? {} : { swing: num(v[5]), pulse: num(v[6]), color: num(v[7]) }) }));
      for (const c of t.costumes) { if (c.name === 'size helper') continue; const b = a[md5ext(c)] || new Uint8Array(0), p = place(c, b); pictures[c.name] = [F.asset(`images/stages/${id}`, c.name, md5ext(c), b).replace(/^images\//, ''), ...p.center, ...p.size]; } F.add(`stages/${id}.json`, pretty({ ...o, pictures, objects }) + '\n');
    },
    week(F, t, a, k) {
      const id = k.id, v = k.v, c = t.costumes.find(x => x.name === 'title') || t.costumes[0], b = a[md5ext(c)] || new Uint8Array(0), p = place(c, b); const file = F.asset('images/storymenu', id, md5ext(c), b).replace(/^images\//, '');
      F.add(`weeks/${id}.json`, pretty({ storyName: v.title, weekName: v.title, songs: v.songs.split(' ').filter(Boolean).map(s => [s]), weekCharacters: v.characters.split(' ').filter(Boolean), order: num(v.order), hideStoryMode: v.story !== 'yes', title: [file, ...p.center, ...p.size], sprite: t.name }, 90) + '\n');
    }
  };
  const EXACT = { // must the sprite stay as it is? Then it becomes a script.
    song: (t, k) => { const n = k.v.difficulties.split(' ').filter(Boolean); return n.length > 0 && n.length <= 4 && new Set(n.map(x => x.toLowerCase())).size === n.length && n.every(x => x === clean(x) && !/^(events|meta|script)$/.test(x)) && t.sounds.every(s => /^(Inst|Voices|Voices-Opponent)$/.test(s.name)) && [1, 2, 3, 4].every(i => i <= n.length || !content(t, 'chart.' + i).length); },
    character: t => t.costumes.length > 0 && content(t, 'placement').length > 0, stage: t => !t.sounds.length, week: t => t.costumes.length === 1 && !t.sounds.length
  };
  const rest = { song: 'data/ID/script.json', character: 'characters/ID.script.json', stage: 'stages/ID.script.json', week: 'weeks/ID.script.json' };

  /* one sprite of the engine: its content, and its code when it is not the normal one */
  function thing(F, t, a, k, usual) {
    write[k.kind](F, t, a, k); if (usual === null) return; const own = shape(t, k); if (own !== usual) F.add(rest[k.kind].replace('ID', k.id), code(F, t, a, k));
  }
  function code(F, t, a, k) { return sprite(F, t, a, { images: 'images/engine/Templates', data: 'scripts/data/templates', sounds: () => 'sounds' }, { skip: CONTENT[k.kind], sounds: [], costumes: k.kind === 'stage' ? t.costumes.filter(c => c.name === 'size helper') : [] }); }
  function sort(targets) {
    const l = targets.map((t, i) => { let k = kind(t); if (k && !EXACT[k.kind](t, k)) k = null; return { t, i, k }; }); const seen = new Set(); for (const x of l) if (x.k) { const id = (x.k.kind + ':' + x.k.id).toLowerCase(); if (seen.has(id)) x.k = null; seen.add(id); } return l;
  }

  /* ------------------------------------------------ the whole game */
  function organize(p, extra = []) {
    const F = new Folder(); const uses = {}; for (const t of p.targets) for (const id of new Set(t.costumes.map(md5ext))) if ((uses[id] = (uses[id] || 0) + 1) > 3) F.shared.add(id); // empty costumes
    const all = sort(p.targets), usual = {}, order = []; F.add('project.json', ''); const engine = p.targets.some(t => t.isStage && Object.values(t.variables).some(v => v[0] === 'engine.name'));
    for (const kd of Object.keys(KINDS)) { const l = all.filter(x => x.k && x.k.kind === kd); if (!l.length) continue; const n = {}; let best = null; for (const x of l) { const s = shape(x.t, x.k); n[s] = (n[s] || 0) + 1; if (!best || n[s] > n[best.s]) best = { s, x }; } usual[kd] = best.s; F.add(`scripts/templates/${kd}.json`, code(F, best.x.t, p.assets, best.x.k)); }
    for (const { t, k } of all.slice().sort((a, b) => (b.t.isStage ? 1 : 0) - (a.t.isStage ? 1 : 0) || (b.t.layerOrder || 0) - (a.t.layerOrder || 0) || b.i - a.i)) {
      if (k) { thing(F, t, p.assets, k, usual[k.kind]); order.push(`${k.kind}:${k.id}`); } else { const d = dirs(t); order.push(F.add(d.code, sprite(F, t, p.assets, d))); }
    }
    F.files[0][1] = pretty({ sprites: order, monitors: p.monitors.filter(m => m.visible || m.opcode === 'data_variable' || m.opcode === 'data_listcontents') }, 200) + '\n';
    const count = k => all.filter(x => x.k && x.k.kind === k).length; return { files: [...F.files.map(f => ['assets/' + f[0], f[1], f[2]]), ...extra], engine, songs: count('song'), characters: count('character'), stages: count('stage'), weeks: count('week'), unknown: unknown(p.targets) };
  }
  /* blocks that need a browser or extra hardware */
  const WORKS = /^(motion|looks|sound|event|control|data|operator|sensing|pen|music|procedures|argument|math|text|colour|note|matrix)_/;
  function unknown(targets) { const s = new Set(); for (const t of targets) for (const b of Object.values(t.blocks)) if (b.opcode && !WORKS.test(b.opcode)) s.add(b.opcode.split('_')[0]); return [...s]; }

  /* ------------------------------------------------ a mod folder: only the chosen sprites */
  function mod(p, chosen, info) {
    const F = new Folder(), all = sort(p.targets).filter(x => chosen.includes(x.t)); const what = [];
    F.add('pack.json', pretty({ name: info.name, description: info.description || '', author: info.author || '', restart: true, runsGlobally: false, color: [255, 79, 163] }, 60) + '\n');
    const normal = {}; for (const k of Object.keys(KINDS)) { const s = window.TEMPLATES && window.TEMPLATES[k]; const i = s && kind(s); if (i) normal[k] = shape(s, i); }
    for (const { t, k } of all) { if (t.isStage) continue; if (k) { thing(F, t, p.assets, k, normal[k.kind] || ''); what.push(`${k.kind} ${k.id}`); } else { const n = clean(t.name.split('//').pop()), d = dirs(t); F.add(`scripts/${n}.json`, sprite(F, t, p.assets, { ...d, images: `images/scripts/${n}`, data: `scripts/data/${n}` })); what.push(`script ${n}`); } }
    const top = clean(info.name); return { files: F.files.map(f => [`${top}/${f[0]}`, f[1], f[2]]), what, folder: top };
  }
  window.Exe = { read, unzip, zip, organize, mod, kind, sort, clean, pretty, box };
})();
