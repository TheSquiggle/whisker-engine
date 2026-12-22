/* Reads charts of other engines and turns them into the line format of the engine.
   chart line:  time lane [length] [type]     lanes 1-4 = opponent, 5-8 = player
   event line:  time name value1 value2 ...                                        */
(function () {
  'use strict';
  const num = x => String(Math.round(x * 100) / 100);
  const word = s => String(s === undefined || s === null ? '' : s).trim().replace(/\s+/g, '');
  const WHO = { 0: 'player', 1: 'opponent', 2: 'girlfriend', bf: 'player', boyfriend: 'player', dad: 'opponent', opponent: 'opponent', gf: 'girlfriend', girlfriend: 'girlfriend', player: 'player' };
  const who = v => WHO[String(v).toLowerCase().trim()] || 'opponent';
  const TYPES = { '': '', normal: '', 'hurt note': 'hurt', hurt: 'hurt', 'alt animation': 'alt', alt: 'alt', 'no animation': 'silent', 'hey!': '', 'gf sing': '' };
  const type = t => { const k = String(t === undefined || t === null || t === false || typeof t === 'number' ? '' : t).toLowerCase(); return k in TYPES ? TYPES[k] : word(t); };

  function lines(notes) {
    const seen = new Set();
    return notes.filter(n => isFinite(n.t) && n.lane >= 1 && n.lane <= 8).sort((a, b) => a.t - b.t || a.lane - b.lane).filter(n => {
      const k = Math.round(n.t) + ' ' + n.lane; if (seen.has(k)) return false; seen.add(k); return true;
    }).map(n => {
      let r = num(n.t) + ' ' + n.lane; const l = n.l > 0 ? n.l : 0;
      if (l > 0 || n.k) r += ' ' + num(l); if (n.k) r += ' ' + n.k; return r;
    });
  }
  const eventLines = ev => ev.map((e, i) => [e, i]).sort((a, b) => a[0].t - b[0].t || a[1] - b[1]).map(([e]) => [num(e.t), ...e.v.map(word)].join(' ').trim());

  /* ---- V-Slice (the official game, 0.3 and newer): one chart file holds all difficulties */
  function vslice(c, meta) {
    const out = { engine: 'V-Slice', difficulties: [], events: [], title: '', artist: '', bpm: 100, player: '', opponent: '', girlfriend: '' };
    if (meta) {
      const p = meta.playData || {}, ch = p.characters || {};
      Object.assign(out, { title: meta.songName || '', artist: meta.artist || '', bpm: ((meta.timeChanges || [])[0] || {}).bpm || 100, player: ch.player || '', opponent: ch.opponent || '', girlfriend: ch.girlfriend || '' });
      (meta.timeChanges || []).slice(1).forEach(t => out.events.push({ t: t.t, v: ['SetBPM', num(t.bpm)] }));
    }
    const names = Object.keys(c.notes); const order = ((meta || {}).playData || {}).difficulties || ['easy', 'normal', 'hard'];
    names.sort((a, b) => (order.indexOf(a) + 99) % 99 - (order.indexOf(b) + 99) % 99);
    for (const d of names) out.difficulties.push({ name: word(d), speed: (c.scrollSpeed || {})[d] || (c.scrollSpeed || {}).default || 1,
      chart: lines(c.notes[d].map(n => ({ t: n.t, lane: n.d < 4 ? n.d + 5 : n.d - 3, l: n.l || 0, k: type(n.k) }))) });
    for (const e of c.events || []) {
      let v = e.v; const beats = x => num((x === undefined ? 4 : x) / 4);
      if (e.e === 'FocusCamera') { if (typeof v !== 'object' || v === null) v = { char: v }; const r = ['FocusCamera', who(v.char || 0)]; if (v.ease && v.ease !== 'CLASSIC') r.push(beats(v.duration), v.ease); out.events.push({ t: e.t, v: r }); }
      else if (e.e === 'ZoomCamera') { if (typeof v !== 'object') v = { zoom: v }; out.events.push({ t: e.t, v: ['ZoomCamera', num(v.zoom || 1), beats(v.duration), v.ease || 'linear'], direct: v.mode === 'direct' }); }
      else if (e.e === 'PlayAnimation') out.events.push({ t: e.t, v: ['PlayAnimation', who(v.target), v.anim] });
      else if (e.e === 'SetCameraBop') out.events.push({ t: e.t, v: ['CameraBop', num(v.rate === undefined ? 4 : v.rate), num(v.intensity === undefined ? 1 : v.intensity)] });
      else if (e.e === 'ScrollSpeed') out.events.push({ t: e.t, v: ['ScrollSpeed', num((v.scroll || 1) / (v.absolute ? out.difficulties[out.difficulties.length - 1].speed : 1)), beats(v.duration), v.ease || 'linear'] });
      else out.events.push({ t: e.t, v: [e.e, ...(typeof v === 'object' && v ? Object.values(v) : [v]).slice(0, 5)] });
    }
    return out;
  }

  /* ---- Psych Engine, Kade Engine and the old game: one file per difficulty, notes sorted into sections */
  function psych(json, name) {
    const s = json.song && typeof json.song === 'object' ? json.song : json; const v1 = /^psych_v1/.test(s.format || json.format || '');
    const out = { engine: v1 ? 'Psych 1.0' : 'Psych / Kade / legacy', difficulties: [], events: [], title: typeof s.song === 'string' ? s.song : '', artist: s.artist || '', bpm: s.bpm || 100, player: s.player1 || 'bf', opponent: s.player2 || 'dad', girlfriend: s.gfVersion || s.player3 || 'gf' };
    const notes = []; let t = 0, bpm = +out.bpm, last = null;
    for (const sec of s.notes || []) {
      if (sec.changeBPM && +sec.bpm > 0 && +sec.bpm !== bpm) { bpm = +sec.bpm; out.events.push({ t, v: ['SetBPM', num(bpm)] }); }
      const focus = sec.gfSection ? 'girlfriend' : sec.mustHitSection ? 'player' : 'opponent';
      if (focus !== last) { out.events.push({ t, v: ['FocusCamera', focus] }); last = focus; }
      for (const n of sec.sectionNotes || []) {
        let d = n[1]; if (d < 0) { psychEvent(out, n[0], n[2], n[3], n[4]); continue; } if (d > 7) continue;
        const mine = v1 ? d < 4 : (d < 4) === !!sec.mustHitSection;
        notes.push({ t: n[0], lane: d % 4 + (mine ? 5 : 1), l: n[2], k: type(n[3]) || (sec.altAnim && !mine ? 'alt' : '') });
      }
      const beats = sec.sectionBeats || (sec.lengthInSteps ? sec.lengthInSteps / 4 : 4); t += beats * 60000 / bpm;
    }
    psychEvents(out, s.events || []);
    const m = /-(easy|hard|erect|nightmare|normal|[a-z0-9]+)\.json$/i.exec(name || '');
    out.difficulties.push({ name: m ? m[1].toLowerCase() : 'normal', speed: s.speed || 1, chart: lines(notes) });
    return out;
  }
  const psychEvents = (out, list) => { for (const e of list) if (Array.isArray(e[1])) for (const x of e[1]) psychEvent(out, e[0], x[0], x[1], x[2]); };
  function psychEvent(out, t, name, a, b) {
    a = a === undefined ? '' : a; b = b === undefined ? '' : b; const beat = 60000 / out.bpm;
    if (name === 'Add Camera Zoom') out.events.push({ t, v: ['Bop', num((parseFloat(a) || 0.015) / 0.015)] });
    else if (name === 'Play Animation') out.events.push({ t, v: ['PlayAnimation', b === '' ? 'opponent' : who(b), a] });
    else if (name === 'Hey!') { const x = String(a).toLowerCase(); if (x !== 'gf' && x !== '1') out.events.push({ t, v: ['PlayAnimation', 'player', 'hey'] }); if (x !== 'bf' && x !== '0') out.events.push({ t, v: ['PlayAnimation', 'girlfriend', 'cheer'] }); }
    else if (name === 'Change Scroll Speed') out.events.push({ t, v: ['ScrollSpeed', num(parseFloat(a) || 1), num((parseFloat(b) || 0) * 1000 / beat)] });
    else if (name === 'Change Character') out.events.push({ t, v: ['ChangeCharacter', who(a), b] });
    else if (name === 'Screen Shake') { const [d, i] = String(a).split(',').map(parseFloat); if (d) out.events.push({ t, v: ['Shake', num((i || 0.01) * 480), num(d * 1000 / beat)] }); }
    else out.events.push({ t, v: [name, a, b] });
  }

  /* ---- Codename Engine */
  function codename(c, meta, name) {
    const out = { engine: 'Codename', difficulties: [], events: [], title: (meta || {}).displayName || (meta || {}).name || '', artist: '', bpm: (meta || {}).bpm || 100, player: 'bf', opponent: 'dad', girlfriend: 'gf' }; const notes = []; const T = c.noteTypes || [];
    c.strumLines.forEach((l, i) => { const mine = l.type === 1 || l.position === 'boyfriend'; const chars = l.characters || []; if (mine) out.player = chars[0] || 'bf'; else if (l.position === 'girlfriend') out.girlfriend = chars[0] || 'gf'; else if (l.position === 'dad') out.opponent = chars[0] || 'dad';
      if (l.type === 2 || (l.position === 'girlfriend' && c.strumLines.length > 2)) return; for (const n of l.notes || []) if (n.id < 4) notes.push({ t: n.time, lane: n.id + (mine ? 5 : 1), l: n.sLen, k: n.type ? type(T[n.type - 1]) : '' }); });
    for (const e of c.events || []) { const p = e.params || [];
      if (e.name === 'Camera Movement') out.events.push({ t: e.time, v: ['FocusCamera', ['opponent', 'player', 'girlfriend'][p[0]] || 'opponent'] });
      else if (e.name === 'BPM Change') out.events.push({ t: e.time, v: ['SetBPM', num(p[0])] });
      else if (e.name === 'Add Camera Zoom') out.events.push({ t: e.time, v: ['Bop', num((p[0] || 0.015) / 0.015)] });
      else out.events.push({ t: e.time, v: [e.name, ...p.slice(0, 5)] }); }
    const m = /([a-z0-9]+)\.json$/i.exec(name || ''); out.difficulties.push({ name: m ? m[1].toLowerCase() : 'normal', speed: c.scrollSpeed || 1, chart: lines(notes) }); return out;
  }

  /* ---- osu!mania, 4 keys: all notes go to the player */
  function osu(text) {
    const get = k => (new RegExp('^' + k + '\\s*:\\s*(.*)$', 'm').exec(text) || [])[1] || '';
    if (get('Mode').trim() !== '3') throw new Error('This .osu file is not an osu!mania map.');
    if (Math.round(+get('CircleSize')) !== 4) throw new Error('Only osu!mania maps with 4 keys work.');
    const out = { engine: 'osu!mania', difficulties: [], events: [], title: get('Title').trim(), artist: get('Artist').trim(), bpm: 0, player: 'bf', opponent: 'dad', girlfriend: 'gf' };
    const part = n => { const i = text.indexOf('[' + n + ']'); if (i < 0) return []; const r = text.slice(i + n.length + 2); const j = r.search(/^\[/m); return (j < 0 ? r : r.slice(0, j)).split(/\r?\n/).map(x => x.trim()).filter(Boolean); };
    let shift = 0;
    for (const l of part('TimingPoints')) { const p = l.split(',').map(Number); if (p[1] > 0) { const b = 60000 / p[1]; if (!out.bpm) { out.bpm = Math.round(b * 1000) / 1000; shift = p[0]; } else out.events.push({ t: p[0], v: ['SetBPM', num(b)] }); } }
    out.bpm = out.bpm || 120; out.note = shift ? 'The first beat of this map is at ' + num(shift) + ' ms. For events in beats, cut that much from the start of the music and the chart.' : '';
    const notes = part('HitObjects').map(l => { const p = l.split(','); const end = +p[3] & 128 ? parseFloat(p[5]) : 0; return { t: +p[2], lane: 5 + Math.min(3, Math.max(0, Math.floor(+p[0] * 4 / 512))), l: end ? end - p[2] : 0, k: '' }; });
    out.difficulties.push({ name: word(get('Version')) || 'normal', speed: 2, chart: lines(notes) }); return out;
  }

  /* files: [{name, text}] -> one result with all difficulties */
  function convert(files) {
    const parsed = files.map(f => { if (/\.osu$/i.test(f.name)) return { name: f.name, osu: f.text }; try { return { name: f.name, json: JSON.parse(f.text.replace(/^\uFEFF/, '').replace(/[\0\s]+$/, '')) }; } catch (e) { throw new Error(f.name + ' is not a JSON file.'); } });
    const meta = (parsed.find(p => p.json && (p.json.playData || (p.json.displayName !== undefined && !p.json.strumLines))) || {}).json; const results = []; let extra = [];
    for (const p of parsed) {
      if (p.osu) { results.push(osu(p.osu)); continue; } const j = p.json; if (j === meta) continue;
      if (j.strumLines) results.push(codename(j, meta || j.meta, p.name));
      else if (j.notes && !Array.isArray(j.notes)) results.push(vslice(j, meta));
      else if ((j.song && Array.isArray(j.song.notes)) || Array.isArray(j.notes)) { const s = j.song && j.song.notes ? j.song : j; if (!s.notes.length && s.events && s.events.length) extra.push(s.events); else results.push(psych(j, p.name)); }
      else if (j.events || (j.song && j.song.events)) extra.push(j.events || j.song.events);
      else throw new Error(p.name + ' is no chart I know.');
    }
    if (!results.length) throw new Error('No chart found in these files. Did you pick the chart file and not only the metadata?');
    const r = results[0]; for (const o of results.slice(1)) { r.difficulties.push(...o.difficulties); if (!r.events.length) r.events = o.events; }
    for (const e of extra) psychEvents(r, e);
    const rank = d => { const i = ['easy', 'normal', 'hard', 'erect', 'nightmare'].indexOf(d.name); return i < 0 ? 9 : i; }; if (results.length > 1) r.difficulties.sort((a, b) => rank(a) - rank(b));
    r.eventLines = eventLines(r.events); r.last = Math.max(0, ...r.difficulties.map(d => { const l = d.chart[d.chart.length - 1]; return l ? +l.split(' ')[0] : 0; })); return r;
  }
  window.Convert = { convert, lines, num, word };
})();
