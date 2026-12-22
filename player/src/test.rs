//! Plays a list of commands with a virtual clock: player --test=commands.txt game.sb3
//! run 1.5 | down a | up a | tap enter 0.3 | get name | list Sprite//Name list | set name value | until name value 20 | shot file.png | mouse x y | click | stats
use crate::value::Value;
use crate::Game;
use std::time::Instant;

fn show(v: &Value) -> String { v.string() }

pub fn run(g: &mut Game, script: &[String]) {
    let fps = if g.vm.set.fps > 0.0 { g.vm.set.fps } else { 60.0 };
    let mut worst = 0.0f64;
    let mut total = 0.0;
    let mut n = 0.0;
    let mut clones = 0;
    let mut human: Option<f64> = None;
    let mut pressed = std::collections::HashSet::new();
    let mut release: Vec<(f64, &'static str)> = vec![];
    g.vm.green_flag();
    macro_rules! one { () => {{
        *g.vm.clock.fake.as_mut().unwrap() += 1000.0 / fps;
        if let Some(e) = human { play_notes(g, e, fps, &mut pressed, &mut release); }
        let t = Instant::now();
        g.vm.step();
        let d = t.elapsed().as_secs_f64() * 1000.0;
        worst = worst.max(d); total += d; n += 1.0; clones = clones.max(g.vm.clones);
    }}; }
    macro_rules! secs { ($s:expr) => { for _ in 0..($s * fps).round() as usize { one!(); } }; }
    for l in script {
        let w: Vec<&str> = l.split('|').next().unwrap().split_whitespace().collect();
        if w.is_empty() || w[0].starts_with('#') { continue; }
        let key = |s: &str| if s.len() == 1 { s.to_uppercase() } else { s.replace('_', " ") };
        let num = |i: usize, d: f64| w.get(i).and_then(|x| x.parse().ok()).unwrap_or(d);
        match w[0] {
            "run" => secs!(num(1, 1.0)),
            "down" => g.vm.key(&key(w[1]), true),
            "up" => g.vm.key(&key(w[1]), false),
            "tap" => { g.vm.key(&key(w[1]), true); secs!(0.07); g.vm.key(&key(w[1]), false); secs!(num(2, 0.3)); }
            "mouse" => g.vm.mouse_move(num(1, 0.0), num(2, 0.0)),
            "press" => g.vm.mouse_button(w[1] == "1", true),
            "click" => { g.vm.mouse_button(true, true); secs!(0.07); g.vm.mouse_button(false, true); secs!(num(1, 0.3)); }
            "answer" => g.vm.give_answer(&w[1..].join(" ")),
            "get" => { let v = g.vm.global(w[1]).map(|i| show(&g.vm.targets[0].vars[i])); println!("{} = {}", w[1], v.unwrap_or("?".into())); }
            "set" => if let Some(i) = g.vm.global(w[1]) { g.vm.targets[0].vars[i] = crate::project::line_value(&w[2..].join(" ")); },
            "list" => {
                let l = if w.len() > 2 { let s = w[1].replace('_', " "); g.vm.sprite_named(&s).and_then(|t| g.vm.sprites[t].list_names.iter().position(|n| n == w[2]).map(|i| g.vm.targets[t].lists[i].clone())) } else { g.vm.global_list(w[1]).map(|i| g.vm.targets[0].lists[i].clone()) };
                println!("{} = {}", w[1..].join(" "), l.map_or("?".into(), |l| l.iter().map(show).collect::<Vec<_>>().join(" ; ")));
            }
            "vars" => { // every global variable and list, to compare with Scratch
                let mut o = String::new();
                for (i, n) in g.vm.sprites[0].var_names.iter().enumerate() { o += &format!("{n}\t{}\n", show(&g.vm.targets[0].vars[i])); }
                for (i, n) in g.vm.sprites[0].list_names.iter().enumerate() { o += &format!("[{n}]\t{}\n", g.vm.targets[0].lists[i].iter().map(show).collect::<Vec<_>>().join("\u{1}")); }
                let _ = std::fs::write(w[1], o);
            }
            "sprites" => { // everything on the stage, from back to front
                let mut o = String::new();
                for &i in &g.vm.layers { let t = &g.vm.targets[i]; let s = &g.vm.sprites[t.sprite]; if t.visible { o += &format!("{}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:?}\n", s.name, s.costume_list[t.costume], t.x, t.y, t.size, t.dir, t.fx); } }
                let _ = std::fs::write(w[1], o);
            }
            "until" => { let i = g.vm.global(w[1]).unwrap(); let mut k = 0.0; while show(&g.vm.targets[0].vars[i]) != w[2].replace('_', " ") && k < num(3, 60.0) * fps { one!(); k += 1.0; } println!("{} after {:.2} s: {}", w[1], k / fps, show(&g.vm.targets[0].vars[i])); }
            "shot" => { let t = Instant::now(); g.draw(); let (a, b) = g.size; let p = g.render.as_ref().unwrap().screenshot(a, b); let _ = image::RgbaImage::from_raw(a as u32, b as u32, p).unwrap().save(w[1]); println!("{} ({:.0} ms, {} MB of pictures)", w[1], t.elapsed().as_secs_f64() * 1000.0, g.render.as_ref().unwrap().memory() >> 20); }
            "human" => human = Some(num(1, 0.0)),
            "at" => { let i = g.vm.global("song.time").unwrap(); let t = num(1, 1.0) * 1000.0; let mut k = 0; while g.vm.targets[0].vars[i].num() < t && k < 20000 { one!(); k += 1; } }
            "keep" => g.keep(),
            "stats" => { println!("clones {clones}, threads {}, frame {:.2} ms, slowest {:.1} ms", g.vm.thread_count(), total / f64::max(n, 1.0), worst); worst = 0.0; total = 0.0; n = 0.0; clones = 0; }
            x => println!("unknown command {x}"),
        }
    }
}

/// Presses the real keys at the times of the notes of Whisker Engine.
fn play_notes(g: &mut Game, err: f64, fps: f64, done: &mut std::collections::HashSet<usize>, rel: &mut Vec<(f64, &'static str)>) {
    let v = |g: &Game, n: &str| g.vm.global(n).map(|i| g.vm.targets[0].vars[i].clone()).unwrap_or(Value::Num(0.0));
    if v(g, "game.state").string() != "play" || v(g, "song.time").num() < -3000.0 { done.clear(); rel.clear(); return; }
    let now = v(g, "song.time").num() + 1000.0 / fps;
    let up: Vec<&str> = rel.iter().filter(|r| r.0 <= now).map(|r| r.1).collect();
    rel.retain(|r| r.0 > now);
    for k in up { g.vm.key(k, false); }
    let l = |g: &Game, n: &str| g.vm.global_list(n).map(|i| g.vm.targets[0].lists[i].iter().map(|v| v.num()).collect::<Vec<f64>>()).unwrap_or_default();
    let (t, la, le) = (l(g, "notes.time"), l(g, "notes.lane"), l(g, "notes.length"));
    for i in 0..t.len() {
        if done.contains(&i) || la[i] < 5.0 { continue; }
        if t[i] + err > now { if t[i] > now + 500.0 { break; } continue; }
        done.insert(i);
        let n = la[i] as usize - 5;
        let k = if i % 2 == 1 { ["left arrow", "down arrow", "up arrow", "right arrow"][n] } else { ["D", "F", "J", "K"][n] };
        if rel.iter().any(|r| r.1 == k) { g.vm.key(k, false); rel.retain(|r| r.1 != k); }
        g.vm.key(k, true);
        rel.push(((t[i] + err + 45.0).max(t[i] + le[i]), k));
    }
}
