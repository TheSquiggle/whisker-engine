//! Keeps chosen variables and lists between two starts, in save.json.
use crate::project::json_value;
use crate::value::Value;
use crate::vm::Vm;
use serde_json::{Map, Value as Json};
use std::path::PathBuf;

pub struct Save { file: PathBuf, names: Vec<String>, last: String }

fn to_json(v: &Value) -> Json {
    match v {
        Value::Num(n) if n.fract() == 0.0 && n.abs() < 9e15 => Json::from(*n as i64),
        Value::Num(n) => serde_json::Number::from_f64(*n).map(Json::Number).unwrap_or(Json::String(v.string())),
        Value::Bool(b) => Json::Bool(*b),
        v => Json::String(v.string()),
    }
}

impl Save {
    pub fn new(file: PathBuf, names: Vec<String>) -> Save { Save { file, names, last: String::new() } }
    /// "opt.*" means every name that starts with "opt."
    fn wants(&self, n: &str) -> bool { self.names.iter().any(|p| match p.strip_suffix('*') { Some(s) => n.starts_with(s), None => p == n }) }
    fn text(&self, vm: &Vm) -> String {
        let (mut v, mut l) = (Map::new(), Map::new());
        for (i, n) in vm.sprites[0].var_names.iter().enumerate() { if self.wants(n) { v.insert(n.clone(), to_json(&vm.targets[0].vars[i])); } }
        for (i, n) in vm.sprites[0].list_names.iter().enumerate() { if self.wants(n) { l.insert(n.clone(), Json::Array(vm.targets[0].lists[i].iter().map(to_json).collect())); } }
        let mut o = Map::new();
        o.insert("variables".into(), Json::Object(v));
        o.insert("lists".into(), Json::Object(l));
        serde_json::to_string_pretty(&Json::Object(o)).unwrap_or_default()
    }
    pub fn load(&mut self, vm: &mut Vm) {
        if self.names.is_empty() { return; }
        if let Some(j) = std::fs::read_to_string(&self.file).ok().and_then(|t| serde_json::from_str::<Json>(&t).ok()) {
            if let Some(m) = j["variables"].as_object() { for (k, v) in m { if self.wants(k) { if let Some(i) = vm.global(k) { vm.targets[0].vars[i] = json_value(v); } } } }
            if let Some(m) = j["lists"].as_object() { for (k, v) in m { if let (true, Some(i), Some(a)) = (self.wants(k), vm.global_list(k), v.as_array()) { vm.targets[0].lists[i] = a.iter().map(json_value).collect(); } } }
        }
        self.last = self.text(vm);
    }
    pub fn store(&mut self, vm: &Vm) {
        if self.names.is_empty() { return; }
        let t = self.text(vm);
        if t == self.last { return; }
        let tmp = self.file.with_extension("tmp");
        if std::fs::write(&tmp, &t).and_then(|_| std::fs::rename(&tmp, &self.file)).is_ok() { self.last = t; }
    }
}

/// Everything changed in the editors of Whisker Engine is written to a mod folder, so they are still there next time.
pub struct Edits { base: PathBuf, last: Vec<(usize, Vec<String>)> }
const MOD: &str = "My Edits";

impl Edits {
    pub fn new(base: PathBuf, vm: &Vm) -> Option<Edits> {
        vm.global_list("songs.id")?;
        let mut e = Edits { base, last: vec![] };
        for i in 1..vm.sprites.len() { if let Some(t) = content(vm, i) { e.last.push((i, t)); } }
        Some(e)
    }
    pub fn check(&mut self, vm: &Vm) {
        for k in 0..self.last.len() {
            let (i, old) = &self.last[k];
            let i = *i;
            let Some(t) = content(vm, i) else { continue };
            if t == *old { continue; }
            let changed: Vec<bool> = t.iter().zip(old).map(|(a, b)| a != b).collect();
            if let Err(e) = self.write(vm, i, &changed) { eprintln!("could not save: {e}"); }
            self.last[k].1 = t;
        }
    }
    fn write(&self, vm: &Vm, i: usize, changed: &[bool]) -> Result<(), String> {
        let id = var(vm, i, "my.id");
        if id.is_empty() || id.contains(['/', '\\', ':']) { return Ok(()); }
        let dir = self.base.join("mods").join(MOD);
        if !dir.is_dir() {
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let _ = std::fs::write(dir.join("pack.json"), format!("{{\n  \"name\": \"{MOD}\",\n  \"description\": \"Everything you save in the editors of the game\"\n}}\n"));
            // the newest changes win, so this mod stands at the top
            let f = self.base.join("mods/modsList.txt");
            let old = std::fs::read_to_string(&f).unwrap_or_default();
            let _ = std::fs::write(&f, format!("{MOD}|1\r\n{old}"));
        }
        let put = |p: String, t: String| -> Result<(), String> { let f = dir.join(p); std::fs::create_dir_all(f.parent().unwrap()).and_then(|_| std::fs::write(&f, t)).map_err(|e| format!("{}: {e}", f.display())) };
        let files = crate::project::Files::new(&self.base);
        if kind(vm, i) == Some("week") { return put(format!("weeks/{id}.json"), week(vm, i, files.json(&format!("weeks/{id}.json"))?)); }
        if kind(vm, i) == Some("stage") { return put(format!("stages/{id}.json"), stage(vm, i, files.json(&format!("stages/{id}.json")).unwrap_or(Json::Null))); }
        if let Some(events) = items(vm, i, "events") {
            let ids = global(vm, "songs.id");
            let Some(n) = ids.iter().position(|x| *x == id) else { return Ok(()) };
            let g = |l: &str| global(vm, l).get(n).cloned().unwrap_or_default();
            let j = |s: String| serde_json::to_string(&s).unwrap_or_default();
            let (names, speeds) = (g("songs.difficulties"), g("songs.speeds"));
            let speeds: Vec<&str> = speeds.split_whitespace().collect();
            let bpm: f64 = g("songs.bpm").parse().unwrap_or(100.0);
            // the settings of the song. A new difficulty gets a file of its own.
            let mut renamed = false;
            if changed[5] {
                let f = format!("data/{id}/meta.json");
                let old = files.json(&f).unwrap_or(Json::Null);
                let (t, more) = meta(vm, i, old);
                renamed = more;
                put(f, t)?;
            }
            for (k, d) in names.split_whitespace().take(4).enumerate() {
                if !changed[k] && !renamed { continue; }
                let lines = items(vm, i, &format!("chart.{}", k + 1)).unwrap_or_default();
                let mut sections: Vec<Vec<String>> = vec![];
                for l in &lines {
                    let w: Vec<&str> = l.split_whitespace().collect();
                    let (Some(t), Some(lane)) = (w.first().and_then(|x| x.parse::<f64>().ok()), w.get(1).and_then(|x| x.parse::<usize>().ok())) else { continue };
                    let s = ((t * bpm / 240000.0 + 1e-6).floor().max(0.0) as usize).min(5000);
                    while sections.len() <= s { sections.push(vec![]); }
                    let kind = w.get(3).map(|k| format!(",{}", j(k.to_string()))).unwrap_or_default();
                    sections[s].push(format!("[{},{},{}{kind}]", w[0], if lane > 4 { lane - 5 } else { lane + 3 }, w.get(2).unwrap_or(&"0")));
                }
                let notes: Vec<String> = sections.iter().map(|s| format!("    {{\"sectionNotes\": [{}], \"sectionBeats\": 4, \"mustHitSection\": true}}", s.join(","))).collect();
                let speed = speeds.get(k).or(speeds.first()).and_then(|s| s.parse::<f64>().ok()).unwrap_or(1.5);
                put(format!("data/{id}/{id}{}.json", if d == "normal" { String::new() } else { format!("-{d}") }), format!("{{\"song\": {{\n  \"song\": {}, \"bpm\": {bpm}, \"speed\": {speed}, \"needsVoices\": true, \"player1\": {}, \"player2\": {}, \"gfVersion\": {}, \"stage\": {}, \"format\": \"afterbeat\",\n  \"notes\": [\n{}\n  ],\n  \"events\": []\n}}}}\n", j(g("songs.name")), j(g("songs.player")), j(g("songs.opponent")), j(g("songs.girlfriend")), j(g("songs.stage")), notes.join(",\n")))?;
            }
            if !changed[4] { return Ok(()); }
            return put(format!("data/{id}/events.txt"), events.iter().map(|l| l.clone() + "\n").collect());
        }
        // a character: only the numbers change
        let mut o = files.json(&format!("characters/{id}.json"))?;
        let set = items(vm, i, "animations").unwrap_or_default();
        let own = o["animations"].as_array().map_or(false, |l| l.iter().any(|a| a["frames"].is_array()));
        for a in o["animations"].as_array_mut().into_iter().flatten() {
            let name: String = a["anim"].as_str().unwrap_or("").split_whitespace().collect();
            let Some(w) = set.iter().map(|l| l.split_whitespace().collect::<Vec<_>>()).find(|w| w.first() == Some(&name.as_str())) else { continue };
            let n = |k: usize| json_num(w.get(k).unwrap_or(&"0"));
            a["fps"] = n(1);
            a["loop"] = Json::Bool(w.get(2) == Some(&"loop"));
            a[if own { "offsets" } else { "nudge" }] = Json::Array(vec![n(3), n(4)]);
        }
        o["placement"] = Json::Array(items(vm, i, "placement").unwrap_or_default().iter().map(|x| json_num(x)).collect());
        put(format!("characters/{id}.json"), serde_json::to_string_pretty(&o).unwrap_or_default())
    }
}
/// A line of the list "settings": the word at the start and the rest
fn settings(vm: &Vm, i: usize) -> Vec<(String, String)> { items(vm, i, "settings").unwrap_or_default().iter().map(|l| l.split_once(' ').map_or((l.clone(), String::new()), |(a, b)| (a.into(), b.into()))).collect() }
fn object(o: Json) -> Json { if o.is_object() { o } else { Json::Object(Map::new()) } }
fn pretty(o: &Json) -> String { serde_json::to_string_pretty(o).unwrap_or_default() + "\n" }
/// A number stays a number, everything else is text.
fn value(s: &str) -> Json { match s.trim().parse::<f64>() { Ok(n) if n.is_finite() => to_json(&Value::Num(n)), _ => Json::String(s.into()) } }

/// The new meta.json of a song, and if a difficulty has a new name
fn meta(vm: &Vm, i: usize, o: Json) -> (String, bool) {
    let mut o = object(o);
    let mut more = false;
    let list = |v: &str| -> Vec<String> { v.split_whitespace().map(String::from).collect() };
    for (k, v) in settings(vm, i) {
        match k.as_str() {
            "title" => o["name"] = Json::String(v),
            "bpm" | "length" | "color" => o[&k] = value(&v),
            "speeds" => o["speeds"] = Json::Array(list(&v).iter().map(|x| value(x)).collect()),
            "girlfriend" => o["girlfriend"] = Json::String(if v == "-" { String::new() } else { v }),
            "difficulties" => {
                let new = list(&v);
                let texts = |j: &Json| -> Vec<String> { j.as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect() };
                let mut old = texts(&o["difficulties"]);
                if old.is_empty() { old = ["easy", "normal", "hard", "erect", "nightmare"].map(String::from).to_vec(); }
                more = new.iter().any(|x| !old.iter().any(|y| x.eq_ignore_ascii_case(y))) || new != old;
                old.extend(texts(&o["hide"]));
                old.retain(|x| !new.iter().any(|y| x.eq_ignore_ascii_case(y)));
                old.dedup();
                if old.is_empty() { o.as_object_mut().unwrap().remove("hide"); } else { o["hide"] = Json::from(old); }
                o["difficulties"] = Json::from(new);
            }
            _ => o[&k] = Json::String(v),
        }
    }
    (pretty(&o), more)
}
fn week(vm: &Vm, i: usize, o: Json) -> String {
    let mut o = object(o);
    for (k, v) in settings(vm, i) {
        match k.as_str() {
            "title" => o["storyName"] = Json::String(v),
            "characters" => o["weekCharacters"] = Json::from(v.split_whitespace().map(|x| if x == "-" { String::new() } else { x.into() }).collect::<Vec<String>>()),
            "order" => o["order"] = value(&v),
            "story" => o["hideStoryMode"] = Json::Bool(v != "yes"),
            // the icons and colors of songs that were already there stay
            "songs" => {
                let old = o["songs"].as_array().cloned().unwrap_or_default();
                let of = |x: &Json| x[0].as_str().or(x.as_str()).unwrap_or("").to_string();
                o["songs"] = Json::Array(v.split_whitespace().map(|n| old.iter().find(|x| of(x) == n || crate::things::song_id(&of(x)) == n).cloned().unwrap_or(Json::from(vec![n.to_string()]))).collect());
            }
            _ => {}
        }
    }
    pretty(&o)
}
fn stage(vm: &Vm, i: usize, o: Json) -> String {
    let mut o = object(o);
    let (spots, rows) = (items(vm, i, "spots").unwrap_or_default(), items(vm, i, "pictures").unwrap_or_default());
    if o["format"] != "afterbeat" {
        // A stage of Psych Engine keeps its file, the changes are written next to it.
        o["edited"] = serde_json::json!({"spots": spots, "pictures": rows});
        return pretty(&o);
    }
    for l in &spots {
        let w: Vec<&str> = l.split_whitespace().collect();
        let n = |k: usize| json_num(w.get(k).unwrap_or(&"0"));
        if w.first() == Some(&"zoom") { o["zoom"] = n(1); } else if w.len() > 4 { o[w[0]] = serde_json::json!({"x": n(1), "y": n(2), "camera": [n(3), n(4)]}); }
    }
    o["objects"] = Json::Array(rows.iter().map(|l| {
        let w: Vec<&str> = l.splitn(9, ' ').collect();
        let n = |k: usize| json_num(w.get(k).unwrap_or(&"0"));
        let mut p = serde_json::json!({"picture": w.get(8).unwrap_or(&""), "x": n(0), "y": n(1), "scroll": n(2), "size": n(3), "layer": w.get(4).unwrap_or(&"back")});
        for (k, name) in [(5, "swing"), (6, "pulse"), (7, "color")] { if w.get(k).map_or(false, |x| *x != "0") { p[name] = n(k); } }
        p
    }).collect());
    pretty(&o)
}
/// What a sprite of the engine is, seen from its lists
fn kind(vm: &Vm, i: usize) -> Option<&'static str> {
    let has = |n: &str| vm.sprites[i].list_names.iter().any(|v| v == n);
    let in_list = |l: &str| global(vm, l).contains(&var(vm, i, "my.id"));
    if has("chart.1") && has("events") { Some("song") } else if has("placement") && has("animations") { Some("character") } else if has("spots") && has("pictures") { Some("stage") } else if has("settings") && (in_list("weeks.id") || vm.sprites[i].name.starts_with("Weeks//")) { Some("week") } else { None }
}
fn json_num(s: &str) -> Json { to_json(&Value::Num(s.trim().parse().unwrap_or(0.0))) }
fn var(vm: &Vm, i: usize, n: &str) -> String { vm.sprites[i].var_names.iter().position(|v| v == n).map(|k| vm.targets[i].vars[k].string()).unwrap_or_default() }
fn items(vm: &Vm, i: usize, n: &str) -> Option<Vec<String>> { vm.sprites[i].list_names.iter().position(|v| v == n).map(|k| vm.targets[i].lists[k].iter().map(|v| v.string()).collect()) }
fn global(vm: &Vm, n: &str) -> Vec<String> { vm.global_list(n).map(|k| vm.targets[0].lists[k].iter().map(|v| v.string()).collect()).unwrap_or_default() }
fn content(vm: &Vm, i: usize) -> Option<Vec<String>> {
    let names: &[&str] = match kind(vm, i)? { "song" => &["chart.1", "chart.2", "chart.3", "chart.4", "events", "settings"], "character" => &["animations", "placement"], "stage" => &["spots", "pictures"], _ => &["settings"] };
    Some(names.iter().map(|n| items(vm, i, n).unwrap_or_default().join("\n")).collect())
}
