// real-time audio test: measures where the music really is, compared with song.raw
const { start } = require('./rig.js'); const G = require('./go.js');
(async () => { const t = await start(process.argv[4] || '/tmp/d.sb3', { fps: 30, out: '/tmp/a' }); await G.toFreeplay(t); await G.play(t, 1, 1); await t.run(0.2);
  await t.pg.evaluate(() => { // follow every buffer source: integrate its rate over the audio clock
    const ac = vm.runtime.audioEngine.audioContext; window.SRC = []; const os = AudioBufferSourceNode.prototype.start; AudioBufferSourceNode.prototype.start = function (...a) { const r = { n: this, dur: this.buffer.duration, t: ac.currentTime, pos: 0, rate: this.playbackRate.value, on: 1 }; SRC.push(r); return os.apply(this, a); };
    const ost = AudioBufferSourceNode.prototype.stop; AudioBufferSourceNode.prototype.stop = function (...a) { const r = SRC.find(r => r.n === this); if (r) r.on = 0; return ost.apply(this, a); };
    const d = Object.getOwnPropertyDescriptor(AudioParam.prototype, 'value'); Object.defineProperty(AudioParam.prototype, 'value', { get: d.get, set(v) { const r = window.SRC && SRC.find(r => r.n.playbackRate === this); if (r) { r.pos += (ac.currentTime - r.t) * r.rate; r.t = ac.currentTime; r.rate = v; } return d.set.call(this, v); }, configurable: true });
    window.where = () => SRC.filter(r => r.on && r.dur > 60).map(r => Math.round((r.pos + (ac.currentTime - r.t) * r.rate) * 1000)); 
    const rt = vm.runtime; ac.resume(); window.t00 = Date.now(); window.n00 = now; window.RT = setInterval(() => { window.now = n00 + Date.now() - t00; const save = now; window.now -= 1000 / FPS; one(); window.now = save; }, 1000 / 30); });
  const w = s => new Promise(r => setTimeout(r, s * 1000)); const tap = async k => { await t.pg.evaluate(k => key(k, true), k); await w(.1); await t.pg.evaluate(k => key(k, false), k); };
  const say = async m => { const o = await t.pg.evaluate(() => { const T = now, st = V('game.state').value; return [st, Math.round(V('song.raw').value + (st === 'play' ? (window.n00 + Date.now() - t00 - V('engine.last_timer').value * 0 - now) : 0)), where(), V('song.muted').value, vm.runtime.audioEngine.audioContext.state].join(' | '); }); console.log(m.padEnd(26), o); };
  await t.set("play.botplay", 1); while ((await t.get("song.time")) < +process.argv[3]) await w(.2); await say("playing");
  
  const P = +process.argv[2], q = +process.argv[3];
  await tap('Enter'); await w(P); await say('paused ' + P); await tap('Enter'); let n = 0; while ((await t.get('game.state')) != 'play') { await w(.1); n++; } await say('resumed after ' + n / 10); await w(2); for (let i = 0; i < 4; i++) { await say('+2'); await w(.13); } await t.end(); })();
