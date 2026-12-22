//! Songs, characters, stages and weeks from folders that look like those of a Friday Night Funkin' mod.
//!
//! assets/project.json lists what the game is made of: "song:bopeebo", "character:bf", "stage:mainStage", "week:week1", or the
//! path of a sprite in assets/scripts. Every mod folder can replace these files and add new ones. The code of a new song or
//! character comes from assets/scripts/templates, only the values are different.
//! Charts, characters, stages and weeks of Psych Engine are understood too.
use crate::project::*;
use crate::value::Value;
use serde_json::{json, Map, Value as Json};
use std::fs;
use std::path::Path;
use std::sync::Arc;

type Res<T> = Result<T, String>;

pub fn load(files: &Files, main: &Json, p: &mut Project) -> Res<()> {
    let mut list: Vec<String> = main.get("sprites").and_then(|v| v.as_array()).ok_or("assets/project.json has no list of sprites")?.iter().filter_map(|v| v.as_str().map(String::from)).collect();
    let mods = &files.roots[..files.roots.len() - 1];
    for m in mods {
        for (kind, id) in inside(m) {
            let e = if kind == "script" { format!("scripts/{id}.json") } else { format!("{kind}:{id}") };
            if list.iter().any(|x| x.eq_ignore_ascii_case(&e)) { continue; }
            if kind != "script" && files.find(&format!("scripts/templates/{kind}.json"), &[]).is_none() { continue; }
            // behind the last one of its kind
            let like = |x: &String| if kind == "script" { x.starts_with("scripts/Scripts") } else { x.starts_with(&format!("{kind}:")) };
            let at = list.iter().rposition(like).map_or(list.len(), |i| i + 1);
            list.insert(at, e);
        }
        p.notes.push(format!("mod: {}", m.file_name().map(|n| n.to_string_lossy()).unwrap_or_default()));
    }
    let n = list.len() as f64;
    for (i, e) in list.iter().enumerate() {
        let r = match e.split_once(':') {
            Some(("song", id)) => song(files, id, &mut p.notes),
            Some(("character", id)) => character(files, id, &mut p.notes),
            Some(("stage", id)) => stage(files, id, &mut p.notes),
            Some(("week", id)) => week(files, id, i, &mut p.notes),
            _ => files.json(e).map(|o| read_sprite(&o, Some(files), &|c| asset(files, c), &mut p.notes)),
        };
        match r {
            // the first sprites of the list start their scripts first, like sprites in front do in Scratch
            Ok(mut sp) => { sp.layer = if sp.is_stage { -1.0 } else { n - i as f64 }; if sp.is_stage { p.sprites.insert(0, sp) } else { p.sprites.push(sp) } }
            Err(x) => p.notes.push(format!("{e}: {x}")),
        }
    }
    if !p.sprites.first().map_or(false, |s| s.is_stage) { return Err("The stage of the game is missing. Are all files in the assets folder?".into()); }
    Ok(())
}

/// What a mod folder adds
fn inside(m: &Path) -> Vec<(&'static str, String)> {
    let mut out = vec![];
    let names = |d: &str| -> Vec<(String, bool)> {
        let mut l: Vec<(String, bool)> = same_dir(m, Path::new(d)).and_then(|d| fs::read_dir(d).ok()).map(|d| d.flatten().map(|e| (e.file_name().to_string_lossy().into_owned(), e.path().is_dir())).collect()).unwrap_or_default();
        l.sort();
        l
    };
    for (n, dir) in names("data") { if dir && !charts(m, &n).is_empty() { out.push(("song", n)); } }
    for (kind, d) in [("character", "characters"), ("stage", "stages"), ("week", "weeks")] {
        for (n, dir) in names(d) { if !dir { if let Some(id) = n.strip_suffix(".json") { out.push((kind, id.into())); } } }
    }
    for (n, dir) in names("stages") { if !dir { if let Some(id) = n.strip_suffix(".lua") { if !out.iter().any(|o| o.0 == "stage" && o.1 == id) { out.push(("stage", id.into())); } } } }
    for (n, dir) in names("scripts") { if !dir { if let Some(id) = n.strip_suffix(".json") { out.push(("script", id.into())); } } }
    out
}

/// The charts in data/<id>: name of the difficulty and name of the file
fn charts(root: &Path, id: &str) -> Vec<(String, String)> {
    let Some(d) = same_dir(root, Path::new(&format!("data/{id}"))) else { return vec![] };
    let low = id.to_lowercase();
    let mut l: Vec<(String, String)> = fs::read_dir(d).map(|d| d.flatten().filter_map(|e| {
        let n = e.file_name().to_string_lossy().into_owned();
        let (stem, end) = n.rsplit_once('.')?;
        if end != "json" && end != "txt" { return None; }
        let rest = stem.to_lowercase();
        let rest = rest.strip_prefix(&low)?;
        if rest.is_empty() { return Some(("normal".to_string(), n)); }
        let k = rest.strip_prefix('-')?;
        if k.is_empty() || k.ends_with("metadata") || k.ends_with("chart") || k == "events" { None } else { Some((k.to_string(), n)) }
    }).collect()).unwrap_or_default();
    let rank = |d: &str| ["easy", "normal", "hard", "erect", "nightmare"].iter().position(|x| *x == d).unwrap_or(9);
    l.sort_by(|a, b| rank(&a.0).cmp(&rank(&b.0)).then(a.0.cmp(&b.0)));
    l.dedup_by(|a, b| a.0 == b.0);
    l
}

// ------------------------------------------------------------------ helpers
fn template(files: &Files, kind: &str, own: &str, notes: &mut Vec<String>) -> Res<(Json, Sprite)> {
    let o = files.json(own).or_else(|_| files.json(&format!("scripts/templates/{kind}.json")))?;
    let sp = read_sprite(&o, Some(files), &|c| asset(files, c), notes);
    Ok((o, sp))
}
fn words(v: &Value) -> String { v.string() }
fn jtext(j: &Json) -> String { words(&json_value(j)) }
fn num(x: f64) -> String { Value::Num((x * 100.0).round() / 100.0).string() }
/// Fills the values into the block that adds the thing to the engine, for example "song %s". start is the beginning of its name.
fn call(blocks: &mut Map<String, Json>, start: &str, values: &[String]) {
    for b in blocks.values_mut() {
        if b["opcode"] != "procedures_call" || !b["mutation"]["proccode"].as_str().map_or(false, |c| c.starts_with(start)) { continue; }
        let ids: Vec<String> = b["mutation"]["argumentids"].as_str().and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default();
        for (i, v) in ids.iter().zip(values) { b["inputs"][i] = json!([1, [10, v]]); }
        return;
    }
}
fn list(sp: &mut Sprite, name: &str, items: Vec<String>) {
    let items: Vec<Value> = items.iter().map(|s| line_value(s)).collect();
    match sp.lists.iter_mut().find(|l| l.1 == name) { Some(l) => l.2 = items, None => sp.lists.push((name.into(), name.into(), items)) }
}
fn word(s: &str) -> String { s.split_whitespace().collect() }
fn numf(j: &Json) -> f64 { j.as_f64().or(j.as_str().and_then(|s| s.trim().parse().ok())).unwrap_or(0.0) }
/// The name of the folder of a song, made from its title
pub fn song_id(t: &str) -> String { t.trim().to_lowercase().chars().filter_map(|c| match c { ' ' => Some('-'), '~' | '&' | '\\' | ';' | ':' | '<' | '>' | '#' | '.' | ',' | '\'' | '"' | '%' | '?' | '!' => None, c => Some(c) }).collect() }
/// The number of the color effect (0 to 200, 0 is red) for an RGB color
fn hue(c: &[f64]) -> f64 {
    if c.len() < 3 { return 130.0; }
    let (hi, lo) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    if hi == lo { return 130.0; }
    let d = hi - lo;
    let h = if hi == c[0] { ((c[1] - c[2]) / d).rem_euclid(6.0) } else if hi == c[1] { (c[2] - c[0]) / d + 2.0 } else { (c[0] - c[1]) / d + 4.0 };
    (h * 60.0 / 1.8).round()
}
fn numbers(j: Option<&Json>) -> Vec<f64> { j.and_then(|v| v.as_array()).map(|l| l.iter().map(numf).collect()).unwrap_or_default() }

// ------------------------------------------------------------------ songs
#[derive(Default)]
struct Chart { speed: f64, lines: Vec<String>, events: Vec<(f64, Vec<String>)>, title: String, artist: String, bpm: f64, player: String, opponent: String, girlfriend: String, stage: String }

fn who(v: &str) -> &'static str { match v.trim().to_lowercase().as_str() { "0" | "bf" | "boyfriend" | "player" => "player", "2" | "gf" | "girlfriend" => "girlfriend", _ => "opponent" } }
fn note_type(j: Option<&Json>) -> String {
    let s = j.and_then(|v| v.as_str()).unwrap_or("");
    match s.to_lowercase().as_str() { "" | "normal" | "hey!" | "gf sing" => String::new(), "hurt note" | "hurt" => "hurt".into(), "alt animation" | "alt" => "alt".into(), "no animation" => "silent".into(), _ => word(s) }
}
fn psych_event(out: &mut Vec<(f64, Vec<String>)>, bpm: f64, t: f64, name: &str, a: &str, b: &str) {
    let beat = 60000.0 / bpm;
    let n = |s: &str| s.trim().parse::<f64>().ok().filter(|x| *x != 0.0);
    let mut add = |v: &[&str]| out.push((t, v.iter().map(|s| word(s)).collect()));
    match name {
        "Add Camera Zoom" => add(&["Bop", &num(n(a).unwrap_or(0.015) / 0.015)]),
        "Play Animation" => add(&["PlayAnimation", if b.is_empty() { "opponent" } else { who(b) }, a]),
        "Hey!" => { let x = a.to_lowercase(); if x != "gf" && x != "1" { add(&["PlayAnimation", "player", "hey"]); } if x != "bf" && x != "0" { add(&["PlayAnimation", "girlfriend", "cheer"]); } }
        "Change Scroll Speed" => add(&["ScrollSpeed", &num(n(a).unwrap_or(1.0)), &num(n(b).unwrap_or(0.0) * 1000.0 / beat)]),
        "Change Character" => add(&["ChangeCharacter", who(a), b]),
        "Screen Shake" => { let p: Vec<f64> = a.split(',').filter_map(|x| x.trim().parse().ok()).collect(); if let Some(d) = p.first() { add(&["Shake", &num(p.get(1).unwrap_or(&0.01) * 480.0), &num(d * 1000.0 / beat)]); } }
        _ => add(&[name, a, b]),
    }
}
fn read_events(j: &Json, own: bool, bpm: f64, out: &mut Vec<(f64, Vec<String>)>) {
    for e in j.as_array().into_iter().flatten() {
        for x in e[1].as_array().into_iter().flatten() {
            let v: Vec<String> = x.as_array().map(|l| l.iter().map(jtext).collect()).unwrap_or_default();
            if v.is_empty() { continue; }
            let t = numf(&e[0]);
            if own { out.push((t, v)) } else { psych_event(out, bpm, t, &v[0], v.get(1).map_or("", |s| s), v.get(2).map_or("", |s| s)) }
        }
    }
}
fn event_lines(mut l: Vec<(f64, Vec<String>)>) -> Vec<String> {
    l.sort_by(|a, b| a.0.total_cmp(&b.0));
    l.into_iter().map(|(t, v)| format!("{} {}", num(t), v.join(" ")).trim().to_string()).collect()
}
/// Reads a chart of Psych Engine or of the older engines. The charts of the converted game have the format "afterbeat".
fn read_chart(j: &Json) -> Chart {
    let s = if j["song"].is_object() { &j["song"] } else { j };
    let format = if s["format"].is_string() { s["format"].as_str() } else { j["format"].as_str() }.unwrap_or("");
    let (own, v1) = (format == "afterbeat", format == "afterbeat" || format.starts_with("psych_v1"));
    let t = |k: &str, d: &str| s[k].as_str().filter(|x| !x.is_empty()).unwrap_or(d).to_string();
    let bpm0 = if numf(&s["bpm"]) > 0.0 { numf(&s["bpm"]) } else { 100.0 };
    let mut c = Chart { speed: if numf(&s["speed"]) > 0.0 { numf(&s["speed"]) } else { 1.0 }, title: t("song", ""), artist: t("artist", ""), bpm: bpm0, player: t("player1", "bf"), opponent: t("player2", "dad"), girlfriend: t("gfVersion", s["player3"].as_str().unwrap_or("gf")), stage: t("stage", ""), ..Default::default() };
    let (mut at, mut bpm, mut last) = (0.0, bpm0, "");
    let mut notes: Vec<(f64, usize, f64, String)> = vec![];
    for sec in s["notes"].as_array().into_iter().flatten() {
        let must = sec["mustHitSection"].as_bool().unwrap_or(false);
        if !own {
            let b = numf(&sec["bpm"]);
            if sec["changeBPM"].as_bool() == Some(true) && b > 0.0 && b != bpm { bpm = b; c.events.push((at, vec!["SetBPM".into(), num(b)])); }
            let focus = if sec["gfSection"].as_bool() == Some(true) { "girlfriend" } else if must { "player" } else { "opponent" };
            if focus != last { c.events.push((at, vec!["FocusCamera".into(), focus.into()])); last = focus; }
        }
        for n in sec["sectionNotes"].as_array().into_iter().flatten() {
            let d = numf(&n[1]);
            if d < 0.0 { psych_event(&mut c.events, bpm0, numf(&n[0]), &jtext(&n[2]), &n[3].as_str().unwrap_or(""), &n[4].as_str().unwrap_or("")); continue; }
            if d > 7.0 { continue; }
            let d = d as usize;
            let mine = if v1 { d < 4 } else { (d < 4) == must };
            let mut k = note_type(n.get(3));
            if k.is_empty() && !mine && sec["altAnim"].as_bool() == Some(true) { k = "alt".into(); }
            notes.push((numf(&n[0]), d % 4 + if mine { 5 } else { 1 }, numf(&n[2]).max(0.0), k));
        }
        let beats = if numf(&sec["sectionBeats"]) > 0.0 { numf(&sec["sectionBeats"]) } else if numf(&sec["lengthInSteps"]) > 0.0 { numf(&sec["lengthInSteps"]) / 4.0 } else { 4.0 };
        at += beats * 60000.0 / bpm;
    }
    notes.sort_by(|a, b| a.0.total_cmp(&b.0).then(if own { std::cmp::Ordering::Equal } else { a.1.cmp(&b.1) }));
    if !own { let mut seen = std::collections::HashSet::new(); notes.retain(|n| seen.insert((n.0.round() as i64, n.1))); }
    c.lines = notes.into_iter().map(|(t, l, len, k)| { let mut r = format!("{} {l}", num(t)); if len > 0.0 || !k.is_empty() { r += &format!(" {}", num(len)); } if !k.is_empty() { r += &format!(" {k}"); } r }).collect();
    read_events(&s["events"], own, bpm0, &mut c.events);
    c
}

/// The week of a song in a mod knows the color for freeplay.
fn week_color(files: &Files, id: &str) -> Option<f64> {
    for r in &files.roots {
        for e in fs::read_dir(r.join("weeks")).into_iter().flatten().flatten() {
            let Ok(j) = (if e.path().extension().map_or(false, |x| x == "json") { read_json(&e.path()) } else { continue }) else { continue };
            for s in j["songs"].as_array().into_iter().flatten() { if s[0].as_str().map_or(false, |n| song_id(n) == id.to_lowercase()) { let c = numbers(s.get(2)); if c.len() == 3 { return Some(hue(&c)); } } }
        }
    }
    None
}

fn song(files: &Files, id: &str, notes: &mut Vec<String>) -> Res<Sprite> {
    let (_, mut sp) = template(files, "song", &format!("data/{id}/script.json"), notes)?;
    let meta = files.json(&format!("data/{id}/meta.json")).unwrap_or(Json::Null);
    // all difficulties of all folders, a mod can replace a single one
    let mut found: Vec<(String, std::path::PathBuf)> = vec![];
    for r in &files.roots { for (d, f) in charts(r, id) { if !found.iter().any(|x| x.0 == d) { found.push((d, same_dir(r, Path::new(&format!("data/{id}"))).unwrap().join(f))); } } }
    let order: Vec<String> = meta["difficulties"].as_array().map(|l| l.iter().map(jtext).collect()).unwrap_or_default();
    // difficulties that were taken out in the Song Editor
    let gone: Vec<String> = meta["hide"].as_array().map(|l| l.iter().map(jtext).collect()).unwrap_or_default();
    found.retain(|f| !gone.iter().any(|x| x.eq_ignore_ascii_case(&f.0)));
    let rank = |d: &str| order.iter().position(|x| x.eq_ignore_ascii_case(d)).unwrap_or(20 + ["easy", "normal", "hard", "erect", "nightmare"].iter().position(|x| *x == d).unwrap_or(9));
    found.sort_by_key(|f| rank(&f.0));
    if found.len() > 4 { notes.push(format!("{id}: only the first four difficulties can be played")); found.truncate(4); }
    let mut c = Chart::default();
    let (mut names, mut speeds) = (vec![], vec![]);
    for (i, (d, f)) in found.iter().enumerate() {
        let k = if f.extension().map_or(false, |e| e == "txt") {
            let t = read_text(f)?;
            let mut k = Chart { speed: 1.5, lines: t.lines().map(|l| l.trim_end().to_string()).collect(), bpm: 100.0, player: "bf".into(), opponent: "dad".into(), girlfriend: "gf".into(), ..Default::default() };
            if t.trim().is_empty() { k.lines.clear(); }
            k
        } else { read_chart(&read_json(f)?) };
        names.push(order.iter().find(|x| x.eq_ignore_ascii_case(d)).cloned().unwrap_or(word(d)));
        speeds.push(meta["speeds"].get(i).map(jtext).unwrap_or(num(k.speed)));
        list(&mut sp, &format!("chart.{}", i + 1), k.lines.clone());
        if i == 0 || (c.events.is_empty() && !k.events.is_empty()) { c = k; }
    }
    if found.is_empty() { return Err("no chart found".into()); }
    for i in found.len()..4 { list(&mut sp, &format!("chart.{}", i + 1), vec![]); }
    let mut ev = std::mem::take(&mut c.events);
    let mut lines = None;
    // the events come from the first folder that has some
    for r in &files.roots {
        if let Some(t) = look(r, &format!("data/{id}/events.txt"), &[]).and_then(|f| read_text(&f).ok()) { lines = Some(t.lines().map(String::from).collect()); break; }
        let Some(f) = look(r, &format!("data/{id}/events.json"), &[]) else { continue };
        match read_json(&f) {
            Ok(j) => {
                let s = if j["song"].is_object() { &j["song"] } else { &j };
                if s["format"] == "afterbeat" { ev.clear(); }
                read_events(&s["events"], s["format"] == "afterbeat", c.bpm, &mut ev);
                break;
            }
            Err(e) => notes.push(e),
        }
    }
    let lines = lines.unwrap_or_else(|| event_lines(ev));
    list(&mut sp, "events", lines);
    // music
    let mut inst = None;
    for (name, tries) in [("Inst", &["Inst"][..]), ("Voices", &["Voices", "Voices-Player", "Voices-bf"]), ("Voices-Opponent", &["Voices-Opponent", "Voices-dad"])] {
        let mut l: Vec<String> = tries.iter().map(|t| format!("songs/{id}/{t}.ogg")).collect();
        // V-Slice puts the name of the character behind "Voices"
        if name != "Inst" { let who = if name == "Voices" { &c.player } else { &c.opponent }; l.push(format!("songs/{id}/Voices-{who}.ogg")); if name == "Voices" { l.swap(0, 1); } }
        // the voices of one song always come from one folder
        for r in &files.roots { if let Some(f) = l.iter().find_map(|n| look(r, n, &MUSIC)) { if name == "Inst" { inst = Some(f.clone()); } sp.sounds.push(Sound { name: name.into(), data: Source::File(f) }); break; } }
    }
    let m = |k: &str, d: String| match meta.get(k) { Some(v) if !v.is_null() => jtext(v), _ => d };
    let length = match meta.get("length") { Some(v) => jtext(v), None => num(inst.and_then(|f| fs::read(f).ok()).map_or(60.0, crate::audio::seconds)) };
    let title = m("name", if c.title.is_empty() { id.replace('-', " ") } else { c.title.clone() });
    sp.name = m("sprite", format!("Songs//{title}"));
    let mut st = m("stage", c.stage.clone());
    if files.find(&format!("stages/{st}.json"), &[]).or(files.find(&format!("stages/{st}.lua"), &[])).is_none() && !st.is_empty() && meta["stage"].is_null() { st = String::new(); }
    if st.is_empty() { st = "mainStage".into(); }
    let nobody = |s: String| if s.trim().is_empty() { "-".to_string() } else { s };
    call(&mut sp.blocks, "song %s", &[id.into()]);
    list(&mut sp, "settings", vec![
        format!("title {title}"), format!("artist {}", m("artist", if c.artist.is_empty() { "Unknown".into() } else { c.artist.clone() })), format!("bpm {}", m("bpm", num(c.bpm))), format!("length {length}"),
        format!("player {}", m("player", c.player.clone())), format!("opponent {}", m("opponent", c.opponent.clone())), format!("girlfriend {}", nobody(m("girlfriend", c.girlfriend.clone()))), format!("stage {st}"),
        format!("difficulties {}", names.join(" ")), format!("speeds {}", speeds.join(" ")), format!("color {}", m("color", num(week_color(files, id).unwrap_or(130.0)))),
    ]);
    Ok(sp)
}

// ------------------------------------------------------------------ characters
struct Cut { x: f64, y: f64, w: f64, h: f64, turned: bool, fx: f64, fy: f64, fw: f64, fh: f64 }
type Atlas = Vec<(String, Vec<(i64, usize)>)>;

fn attribute(tag: &str, n: &str) -> Option<String> {
    let mut at = 0;
    while let Some(i) = tag[at..].find(n) {
        let a = at + i;
        at = a + n.len();
        if a > 0 && !tag.as_bytes()[a - 1].is_ascii_whitespace() { continue; }
        let r = tag[at..].trim_start().strip_prefix('=')?.trim_start();
        let q = r.chars().next()?;
        return r[1..].split(q).next().map(|s| s.replace("&amp;", "&").replace("&quot;", "\"").replace("&apos;", "'").replace("&lt;", "<").replace("&gt;", ">"));
    }
    None
}
/// Sparrow XML: the frames, sorted by the part of the name before the number
fn read_atlas(text: &str) -> (Vec<Cut>, Atlas) {
    let (mut cuts, mut names): (Vec<Cut>, Atlas) = (vec![], vec![]);
    for t in text.split("<SubTexture").skip(1) {
        let t = &t[..t.find('>').unwrap_or(t.len())];
        let g = |k: &str| attribute(t, k).and_then(|v| v.parse::<f64>().ok());
        let Some(name) = attribute(t, "name") else { continue };
        let (w, h) = (g("width").unwrap_or(1.0), g("height").unwrap_or(1.0));
        let turned = attribute(t, "rotated").as_deref() == Some("true");
        let (lw, lh) = if turned { (h, w) } else { (w, h) };
        cuts.push(Cut { x: g("x").unwrap_or(0.0), y: g("y").unwrap_or(0.0), w, h, turned, fx: g("frameX").unwrap_or(0.0), fy: g("frameY").unwrap_or(0.0), fw: g("frameWidth").filter(|v| *v > 0.0).unwrap_or(lw), fh: g("frameHeight").filter(|v| *v > 0.0).unwrap_or(lh) });
        let digits = name.chars().rev().take_while(|c| c.is_ascii_digit()).count().min(4);
        let (p, n) = name.split_at(name.len() - digits);
        let e = (n.parse().unwrap_or(0), cuts.len() - 1);
        match names.iter_mut().find(|x| x.0 == p) { Some(x) => x.1.push(e), None => names.push((p.into(), vec![e])) }
    }
    for n in &mut names { n.1.sort(); }
    (cuts, names)
}
/// The frames of one animation: all pictures whose names start with its name
fn frames_of(names: &Atlas, want: &str, indices: &[f64]) -> Vec<usize> {
    let mut l: Vec<&(String, Vec<(i64, usize)>)> = names.iter().filter(|n| n.0.starts_with(want)).collect();
    l.sort_by_key(|n| n.0.len());
    let mut fr: Vec<(i64, usize)> = l.first().map(|n| n.1.clone()).unwrap_or_default();
    if fr.is_empty() { if let Some(n) = names.iter().find(|n| want.starts_with(n.0.as_str()) && !n.0.is_empty()) { fr = n.1.iter().filter(|f| want.ends_with(&f.0.to_string())).cloned().collect(); } }
    if !indices.is_empty() { return indices.iter().filter_map(|i| fr.iter().find(|f| f.0 == *i as i64).or(fr.get(*i as usize)).map(|f| f.1)).collect(); }
    fr.into_iter().map(|f| f.1).collect()
}

const PX: f64 = 0.375; // a pixel of the 1280x720 game in Scratch units

fn picture(files: &Files, name: &str) -> Option<std::path::PathBuf> { files.find(name, &PICTURES) }
fn entry(files: &Files, dir: &str, name: String, f: &Json, notes: &mut Vec<String>) -> Arc<Costume> {
    // ["file", centre x, centre y, width, height]
    let v = numbers(Some(f));
    let file = format!("{dir}{}", f[0].as_str().unwrap_or(""));
    let src = match picture(files, &file) { Some(p) => Source::File(p), None => { notes.push(format!("{file} is missing")); Source::Missing(file) } };
    Arc::new(make_costume(&name, src, (v.get(1).copied().unwrap_or(0.0), v.get(2).copied().unwrap_or(0.0)), 1.0, if v.len() > 4 { Some((v[3], v[4])) } else { None }))
}

fn character(files: &Files, id: &str, notes: &mut Vec<String>) -> Res<Sprite> {
    let (_, mut sp) = template(files, "character", &format!("characters/{id}.script.json"), notes)?;
    let j = files.json(&format!("characters/{id}.json"))?;
    let image = j["image"].as_str().map_or(format!("characters/{id}"), String::from).replace('\\', "/");
    let anims: Vec<Json> = j["animations"].as_array().cloned().unwrap_or_default();
    let color = numbers(j.get("healthbar_colors"));
    let color = if color.len() == 3 { format!("#{:02X}{:02X}{:02X}", color[0] as u8, color[1] as u8, color[2] as u8) } else { "#A1A1A1".into() };
    let icon = j["healthicon"].as_str().unwrap_or(id).to_string();
    let scale = if numf(&j["scale"]) > 0.0 { numf(&j["scale"]) } else { 1.0 };
    let mut cs: Vec<Arc<Costume>> = vec![];
    let mut settings = vec![];
    let mut placement = numbers(j.get("placement"));
    let name_of = |a: &Json| word(a["anim"].as_str().unwrap_or("idle"));
    let line = |a: &Json, x: f64, y: f64| format!("{} {} {} {} {}", name_of(a), num(if numf(&a["fps"]) > 0.0 { numf(&a["fps"]) } else { 24.0 }), if a["loop"].as_bool() == Some(true) { "loop" } else { "once" }, num(x), num(y));
    let own = anims.iter().any(|a| a["frames"].is_array());
    let nudge = |a: &Json| { let o = numbers(a.get("nudge")); (o.first().copied().unwrap_or(0.0), o.get(1).copied().unwrap_or(0.0)) };
    let sheet = image.split(',').next().unwrap_or("").trim().to_string();
    if own {
        for a in &anims {
            let o = numbers(a.get("offsets"));
            settings.push(line(a, o.first().copied().unwrap_or(0.0), o.get(1).copied().unwrap_or(0.0)));
            for (i, f) in a["frames"].as_array().into_iter().flatten().enumerate() { cs.push(entry(files, &format!("images/{image}/"), format!("{} {}", name_of(a), i + 1), f, notes)); }
        }
    } else if let Some(xml) = files.find(&format!("images/{sheet}.xml"), &[]) {
        let png = xml.with_extension("png");
        let sh = Arc::new(Sheet::new(if png.is_file() { png } else { files.find(&format!("images/{sheet}.png"), &[]).ok_or(format!("images/{sheet}.png is missing"))? }));
        let (cuts, names) = read_atlas(&read_text(&xml)?);
        let list: Vec<(&Json, Vec<usize>)> = anims.iter().map(|a| (a, frames_of(&names, a["name"].as_str().unwrap_or(""), &numbers(a.get("indices"))))).filter(|a| !a.1.is_empty()).collect();
        let base = list.iter().find(|a| a.0["anim"] == "idle").or(list.iter().find(|a| a.0["anim"] == "danceLeft")).or(list.first()).ok_or("no animation was found in the picture")?;
        let off = |a: &Json| { let o = numbers(a.get("offsets")); (o.first().copied().unwrap_or(0.0), o.get(1).copied().unwrap_or(0.0)) };
        let (b, o0) = (&cuts[base.1[0]], off(base.0));
        let k = PX * scale;
        let mut done = std::collections::HashSet::new();
        for (a, fr) in &list {
            if !done.insert(name_of(a)) { continue; }
            // The centre is the middle of the idle pose. Offsets move the picture, so they move the centre the other way.
            let o = off(a);
            let (ax, ay) = (b.fw / 2.0 + (o.0 - o0.0) / scale, b.fh / 2.0 + (o.1 - o0.1) / scale);
            for (i, f) in fr.iter().enumerate() {
                let c = &cuts[*f];
                let (w, h) = if c.turned { (c.h, c.w) } else { (c.w, c.h) };
                cs.push(Arc::new(Costume { name: format!("{} {}", name_of(a), i + 1), data: Source::Cut(sh.clone(), [c.x as u32, c.y as u32, c.w as u32, c.h as u32], c.turned), svg: false, size: (w * k, h * k), center: ((ax + c.fx) * k, (ay + c.fy) * k) }));
            }
            let n = nudge(a);
            settings.push(line(a, n.0, n.1));
        }
        let middle = (b.fh * k / 2.0 * 10.0).round() / 10.0;
        if placement.len() < 6 { placement = vec![0.0, middle, 1.0, 0.0, middle, 1.0]; }
    } else {
        // a folder of pictures: "idle 1.png", "idle 2.png", ...
        let mut middle = 0.0;
        for a in &anims {
            let mut i = 1;
            while let Some(p) = picture(files, &format!("images/{image}/{} {i}.png", name_of(a))) {
                let mut c = make_costume(&format!("{} {i}", name_of(a)), Source::File(p), (0.0, 0.0), 1.0, None);
                c.size = (c.size.0 * PX * scale, c.size.1 * PX * scale);
                c.center = (c.size.0 / 2.0, c.size.1 / 2.0);
                if middle == 0.0 { middle = c.size.1 / 2.0; } else { c.center.1 = c.size.1 - middle; }
                cs.push(Arc::new(c));
                i += 1;
            }
            let n = nudge(a);
            settings.push(line(a, n.0, n.1));
        }
        if cs.is_empty() { return Err(format!("images/{image} was not found (a PNG with XML, or a folder with pictures)")); }
        if placement.len() < 6 { placement = vec![0.0, middle, 1.0, 0.0, middle, 1.0]; }
    }
    // health icons
    if let Some(l) = j["icons"].as_array() { for (i, f) in l.iter().enumerate() { cs.push(entry(files, "images/", format!("icon {}", i + 1), f, notes)); } }
    else {
        match picture(files, &format!("images/icons/icon-{icon}.png")).or(picture(files, &format!("images/icons/{icon}.png"))) {
            Some(p) if p.extension().map_or(false, |e| e != "svg") => {
                let (w, h) = image::image_dimensions(&p).unwrap_or((150, 150));
                let n = (w as f64 / h as f64).round().max(1.0) as u32;
                let sh = Arc::new(Sheet::new(p));
                let (cw, k) = (w / n, 56.25 / h as f64);
                for i in 0..n.min(2) { cs.push(Arc::new(Costume { name: format!("icon {}", i + 1), data: Source::Cut(sh.clone(), [i * cw, 0, cw, h], false), svg: false, size: (cw as f64 * k, 56.25), center: (cw as f64 * k / 2.0, 28.125) })); }
            }
            Some(p) => cs.push(Arc::new(make_costume("icon 1", Source::File(p.clone()), (28.0, 28.0), 1.0, Some((56.0, 56.0))))),
            None => { let s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"50\" height=\"50\" viewBox=\"0 0 50 50\"><circle cx=\"25\" cy=\"25\" r=\"21\" fill=\"{color}\" stroke=\"#000\" stroke-width=\"4\"/></svg>"); cs.push(Arc::new(Costume { name: "icon 1".into(), data: Source::Bytes(Arc::from(s.into_bytes())), svg: true, size: (50.0, 50.0), center: (25.0, 25.0) })); }
        }
    }
    sp.costumes = cs;
    sp.name = j["sprite"].as_str().map_or(format!("Characters//{id}"), String::from);
    list(&mut sp, "animations", settings);
    list(&mut sp, "placement", placement.iter().map(|v| Value::Num(*v).string()).collect());
    let steps = if j["sing_steps"].is_null() { let d = numf(&j["sing_duration"]); num(if d > 0.0 { (d * 2.0).round() } else { 8.0 }) } else { jtext(&j["sing_steps"]) };
    let side = j["looks_to"].as_str().unwrap_or(if j["flip_x"].as_bool() == Some(true) { "left" } else { "right" });
    let has = |n: &str| anims.iter().any(|a| a["anim"] == n);
    let speakers = j["on_speakers"].as_bool().unwrap_or(!own && has("danceLeft") && id.starts_with("gf"));
    let beats = if j["dance_every"].is_null() { "1".into() } else { jtext(&j["dance_every"]) };
    call(&mut sp.blocks, "character %s", &[id.into(), j["bar_color"].as_str().map_or(color, String::from), side.into(), steps, beats, if speakers { "yes".into() } else { "no".into() }]);
    Ok(sp)
}

// ------------------------------------------------------------------ stages
fn stage(files: &Files, id: &str, notes: &mut Vec<String>) -> Res<Sprite> {
    let (_, mut sp) = template(files, "stage", &format!("stages/{id}.script.json"), notes)?;
    let j = files.json(&format!("stages/{id}.json")).unwrap_or(Json::Null);
    let (mut spots, mut rows): (Vec<String>, Vec<String>) = (vec![], vec![]);
    call(&mut sp.blocks, "stage %s", &[id.into()]);
    sp.name = j["sprite"].as_str().map_or(format!("Stages//{id}"), String::from);
    if j["format"] == "afterbeat" {
        spots.push(format!("zoom {}", jtext(&j["zoom"])));
        for w in ["player", "opponent", "girlfriend"] { let s = &j[w]; if s.is_object() { spots.push(format!("{w} {} {} {} {}", jtext(&s["x"]), jtext(&s["y"]), jtext(&s["camera"][0]), jtext(&s["camera"][1]))); } }
        for (n, f) in j["pictures"].as_object().into_iter().flatten() { sp.costumes.push(entry(files, "images/", n.clone(), f, notes)); }
        for o in j["objects"].as_array().into_iter().flatten() {
            let v = |k: &str, d: &str| if o[k].is_null() { d.to_string() } else { jtext(&o[k]) };
            rows.push(format!("{} {} {} {} {} {} {} {} {}", v("x", "0"), v("y", "0"), v("scroll", "1"), v("size", "100"), v("layer", "back"), v("swing", "0"), v("pulse", "0"), v("color", "0"), v("picture", "")));
        }
        list(&mut sp, "spots", spots);
        list(&mut sp, "pictures", rows);
        return Ok(sp);
    }
    // Psych Engine: the positions are the top left corners of the characters. The numbers added are where the feet are.
    let lua = files.text(&format!("stages/{id}.lua")).unwrap_or_default();
    if j.is_null() && lua.is_empty() { return Err("the file has a mistake".into()); }
    let zoom = if numf(&j["defaultZoom"]) > 0.0 { numf(&j["defaultZoom"]) } else { 0.9 };
    spots.push(format!("zoom {}", num(zoom)));
    for (w, k, d, add, cam, base) in [("player", "boyfriend", [770.0, 100.0], [219.5, 785.0], "camera_boyfriend", [-37.5, 37.5]), ("opponent", "opponent", [100.0, 100.0], [235.0, 785.0], "camera_opponent", [56.25, 37.5]), ("girlfriend", "girlfriend", [400.0, 130.0], [351.5, 657.0], "camera_girlfriend", [0.0, 0.0])] {
        let p = numbers(j.get(k));
        let (x, y) = (p.first().copied().unwrap_or(d[0]) + add[0], p.get(1).copied().unwrap_or(d[1]) + add[1]);
        let c = numbers(j.get(cam));
        let hide = w == "girlfriend" && j["hide_girlfriend"].as_bool() == Some(true);
        spots.push(format!("{w} {} {} {} {}", num((x - 660.0) * PX), num((560.0 - y) * PX - if hide { 5000.0 } else { 0.0 }), num(base[0] + c.first().copied().unwrap_or(0.0) * PX), num(base[1] - c.get(1).copied().unwrap_or(0.0) * PX)));
    }
    // picture, x, y, scale x, scroll, layer, ghost is not possible
    struct Prop { image: String, x: f64, y: f64, scale: (f64, f64), scroll: f64, layer: &'static str, anim: String, flip: bool }
    let mut props: Vec<Prop> = vec![];
    let mut layer = "back";
    for o in j["objects"].as_array().into_iter().flatten() {
        match o["type"].as_str().unwrap_or("") {
            "gf" | "gfGroup" => layer = "middle", "boyfriend" | "bf" | "boyfriendGroup" | "dad" | "dadGroup" => layer = "front",
            "sprite" | "animatedSprite" => {
                let two = |k: &str, d: f64| { let v = numbers(o.get(k)); (v.first().copied().unwrap_or(d), v.get(1).copied().unwrap_or(d)) };
                props.push(Prop { image: o["image"].as_str().unwrap_or("").into(), x: numf(&o["x"]), y: numf(&o["y"]), scale: two("scale", 1.0), scroll: two("scroll", 1.0).0, layer, anim: o["animations"][0]["name"].as_str().unwrap_or("").into(), flip: o["flipX"].as_bool() == Some(true) });
            }
            _ => {}
        }
    }
    let mut tags: Vec<(String, Prop, Option<bool>)> = vec![];
    for l in lua.lines() {
        let l = l.trim();
        if l.starts_with("--") { continue; }
        let Some((name, rest)) = l.split_once('(') else { continue };
        let a: Vec<String> = rest[..rest.rfind(')').unwrap_or(rest.len())].split(',').map(|x| x.trim().trim_matches(|c| c == '\'' || c == '"').to_string()).collect();
        let n = |i: usize, d: f64| a.get(i).and_then(|x| x.parse::<f64>().ok()).unwrap_or(d);
        let name = name.trim();
        if (name == "makeLuaSprite" || name == "makeAnimatedLuaSprite") && a.len() > 1 { tags.push((a[0].clone(), Prop { image: a[1].clone(), x: n(2, 0.0), y: n(3, 0.0), scale: (1.0, 1.0), scroll: 1.0, layer: "back", anim: String::new(), flip: false }, None)); continue; }
        let Some(t) = tags.iter_mut().find(|t| Some(&t.0) == a.first()) else { continue };
        match name {
            "setScrollFactor" | "setLuaSpriteScrollFactor" => t.1.scroll = n(1, 1.0), "scaleObject" | "scaleLuaSprite" => t.1.scale = (n(1, 1.0), n(2, n(1, 1.0))),
            "addLuaSprite" => t.2 = Some(a.get(1).map_or(false, |x| x == "true")), "addAnimationByPrefix" | "luaSpriteAddAnimationByPrefix" if t.1.anim.is_empty() => t.1.anim = a.get(2).cloned().unwrap_or_default(), _ => {}
        }
    }
    let order: Vec<String> = lua.lines().filter_map(|l| { let l = l.trim(); l.strip_prefix("addLuaSprite(").and_then(|r| r.split(|c| c == ',' || c == ')').next()).map(|x| x.trim().trim_matches(|c| c == '\'' || c == '"').to_string()) }).collect();
    tags.retain(|t| t.2.is_some());
    tags.sort_by_key(|t| order.iter().position(|o| *o == t.0));
    for (_, mut p, front) in tags { if front == Some(true) { p.layer = "front"; } props.push(p); }
    for (i, o) in props.into_iter().enumerate() {
        let Some(file) = picture(files, &format!("images/{}.png", o.image)) else { if !o.image.is_empty() { notes.push(format!("stage {id}: images/{}.png is missing", o.image)); } continue };
        let name = format!("picture {}", i + 1);
        let mut c = make_costume(&name, Source::File(file.clone()), (0.0, 0.0), 1.0, None);
        let (mut w, mut h) = c.size;
        if let Some(x) = files.text(&format!("images/{}.xml", o.image)) {
            // an animated picture stands still in its first frame
            let (cuts, names) = read_atlas(&x);
            if let Some(f) = frames_of(&names, &o.anim, &[]).first().map(|f| &cuts[*f]) { let (a, b) = if f.turned { (f.h, f.w) } else { (f.w, f.h) }; w = a; h = b; c.data = Source::Cut(Arc::new(Sheet::new(file)), [f.x as u32, f.y as u32, f.w as u32, f.h as u32], f.turned); }
        }
        let (sw, sh) = (w * o.scale.0, h * o.scale.1);
        c.size = (sw * PX, sh * PX);
        if o.flip { c.name = name.clone(); }
        c.center = (c.size.0 / 2.0, c.size.1 / 2.0);
        sp.costumes.push(Arc::new(c));
        rows.push(format!("{} {} {} 100 {} 0 0 0 {name}", num((o.x + sw / 2.0 - 640.0 - 20.0 * o.scroll) * PX), num((360.0 + 200.0 * o.scroll - o.y - sh / 2.0) * PX), num(o.scroll), o.layer));
    }
    // changes made in the Stage Editor
    let lines = |k: &str, d: Vec<String>| j["edited"][k].as_array().map(|l| l.iter().map(jtext).collect()).unwrap_or(d);
    let (spots, rows) = (lines("spots", spots), lines("pictures", rows));
    list(&mut sp, "spots", spots);
    list(&mut sp, "pictures", rows);
    Ok(sp)
}

// ------------------------------------------------------------------ weeks
fn week(files: &Files, id: &str, nr: usize, notes: &mut Vec<String>) -> Res<Sprite> {
    let (_, mut sp) = template(files, "week", &format!("weeks/{id}.script.json"), notes)?;
    let j = files.json(&format!("weeks/{id}.json"))?;
    sp.name = j["sprite"].as_str().map_or(format!("Weeks//{id}"), String::from);
    let songs: Vec<String> = j["songs"].as_array().into_iter().flatten().filter_map(|s| s[0].as_str().or(s.as_str())).map(|n| if files.roots.iter().any(|r| same_dir(r, Path::new(&format!("data/{n}"))).is_some()) && !n.contains(' ') { n.to_string() } else { song_id(n) }).collect();
    let title = j["storyName"].as_str().filter(|t| !t.is_empty()).or(j["weekName"].as_str()).unwrap_or(id).to_string();
    let props = j["weekCharacters"].as_array().map(|l| l.iter().map(|c| { let c = jtext(c); if c.is_empty() { "-".into() } else { word(&c) } }).collect::<Vec<_>>().join(" ")).unwrap_or("dad bf gf".into());
    let story = if j["hideStoryMode"].as_bool() == Some(true) { "no" } else { "yes" };
    let order = if j["order"].is_null() { num(100.0 + nr as f64) } else { jtext(&j["order"]) };
    call(&mut sp.blocks, "week %s", &[id.into()]);
    list(&mut sp, "settings", vec![format!("title {title}"), format!("songs {}", songs.join(" ")), format!("characters {props}"), format!("order {order}"), format!("story {story}")]);
    let c = if j["title"].is_array() { entry(files, "images/", "title".into(), &j["title"], notes) } else if let Some(p) = picture(files, &format!("images/storymenu/{id}.png")) {
        let mut c = make_costume("title", Source::File(p), (0.0, 0.0), 1.0, None);
        c.size = (c.size.0 * PX, c.size.1 * PX);
        c.center = (c.size.0 / 2.0, c.size.1 / 2.0);
        Arc::new(c)
    } else {
        // no picture: the name of the week in big letters
        let t: String = j["weekName"].as_str().unwrap_or(id).to_uppercase().chars().map(|c| match c { '&' => "&amp;".into(), '<' => "&lt;".into(), c => c.to_string() }).collect();
        let w = crate::overlay::width(&t, 34.0) * 1.05 + 30.0;
        let s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"54\" viewBox=\"0 0 {w} 54\"><text x=\"{}\" y=\"39\" font-family=\"Marker\" font-size=\"36\" text-anchor=\"middle\" fill=\"#fff\" stroke=\"#000\" stroke-width=\"7\" stroke-linejoin=\"round\" paint-order=\"stroke\">{t}</text></svg>", w / 2.0);
        Arc::new(Costume { name: "title".into(), data: Source::Bytes(Arc::from(s.into_bytes())), svg: true, size: (w, 54.0), center: (w / 2.0, 27.0) })
    };
    sp.costumes = vec![c];
    Ok(sp)
}
