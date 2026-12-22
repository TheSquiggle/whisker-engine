// helper: open a song through the menus. go(t, rows down, clicks right on difficulty)
exports.at = (t, s) => t.until(`V('song.time').value>=${s * 1000} || V('game.state').value!='play'`, 150);
// a simulated human: presses the real keys at the note times (plus an error in ms)
exports.human = (t, err = 0) => t.pg.evaluate(err => { const K = ['ArrowLeft', 'ArrowDown', 'ArrowUp', 'ArrowRight'], K2 = ['d', 'f', 'j', 'k']; let done = new Set(), rel = []; window.sent = 0;
  window.watch = () => { if (V('game.state').value !== 'play' || V('song.time').value < -3000) { done = new Set(); rel = []; return; }
    const now = V('song.time').value + 1000 / FPS, T = V('notes.time').value, La = V('notes.lane').value, Le = V('notes.length').value, Ty = V('notes.type').value;
    rel = rel.filter(r => { if (r[0] <= now) { key(r[1], false); return false; } return true; });
    for (let i = 0; i < T.length; i++) { if (done.has(i) || La[i] < 5) continue; const at = +T[i] + (typeof err === 'number' ? err : 0); if (at > now) { if (T[i] > now + 500) break; continue; }
      done.add(i); if (+Ty[i] === 1 || String(Ty[i]) === '1') { if (window.skipHurt) continue; } const l = La[i] - 5; const k = (i % 2) ? K[l] : K2[l]; rel = rel.filter(r => { if (r[1] === k) { key(k, false); return false; } return true; }); key(k, true); sent++; rel.push([Math.max(at + 45, +T[i] + (+Le[i])), k]); } }; }, err);

// the main menu: 0 Play, 1 Options, 2 Credits
exports.main = async t => { await t.run(1.2); await t.tap('Enter', 0.6); await t.tap('Enter', 2.2); };
exports.row = async (t, n, key = 'ArrowDown') => { for (let i = 0; i < n; i++) await t.tap(key, 0.15); await t.run(0.4); await t.tap('Enter', 2.2); };
exports.open = async (t, n) => { await exports.main(t); await exports.row(t, n); };
// the cards of the play menu: 0 Story, 1 Freeplay, 2 Marathon, 3 Endless, 4 Survival, 5 Modifiers
exports.card = async (t, n) => { await exports.open(t, 0); await exports.row(t, n, 'ArrowRight'); };
// the editors, opened with 7: 0 Charts, 1 Modcharts, 2 Characters, 3 Stages, 4 Weeks, 5 Songs
exports.editor = async (t, n) => { await exports.main(t); await t.tap('7', 2.2); if (n >= 0) await exports.row(t, n, 'ArrowRight'); };
exports.answer = (t, words) => t.pg.evaluate(w => { vm.runtime.emit('ANSWER', w); }, words);
exports.toFreeplay = async t => exports.card(t, 1);
exports.play = async (t, down, right = 0) => { for (let i = 0; i < down; i++) await t.tap('ArrowDown', 0.15); for (let i = 0; i < right; i++) await t.tap('ArrowRight', 0.15); await t.run(1); await t.tap('Enter', 1.5); await t.until("V('song.running').value==1", 8); };
