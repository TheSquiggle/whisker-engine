//! The virtual machine: runs the scripts in the same order and with the same yields as scratch-vm.
use crate::audio::Audio;
use crate::compile::{Code, Compiler, HatKind, Op, Scope, EFFECTS, STAGE_LIST};
use crate::project::{Project, Sprite};
use crate::skins::{Pose, Skins};
use crate::value::*;
use rustc_hash::FxHashMap;
use serde_json::Value as Json;
use std::collections::{BTreeSet, HashSet};
use std::rc::Rc;
use std::time::Instant;

pub struct Settings { pub width: f64, pub height: f64, pub fps: f64, pub turbo: bool, pub fencing: bool, pub limits: bool, pub max_clones: usize, pub smooth: bool, pub username: String }

pub struct SpriteRt {
    pub name: String,
    pub code: Rc<Code>,
    pub skins: Vec<usize>,
    costume_names: FxHashMap<String, usize>,
    pub costume_list: Vec<String>,
    sounds: FxHashMap<String, usize>,
    pub sound_ids: Vec<usize>,
    /// scripts for every message, clicks, keys and so on
    bc: Vec<Vec<u32>>,
    pub var_names: Vec<String>,
    pub list_names: Vec<String>,
}

#[derive(Clone)]
pub struct Pen { pub down: bool, pub hue: f64, pub sat: f64, pub bri: f64, pub alpha: f64, pub shade: f64, pub size: f64 }

#[derive(Clone)]
pub struct Say { pub text: String, pub think: bool, pub id: u64, pub right: bool, pub order: u64 }

pub struct Target {
    pub sprite: usize,
    pub original: bool,
    pub alive: bool,
    pub vars: Vec<Value>,
    pub lists: Vec<Vec<Value>>,
    pub x: f64, pub y: f64, pub dir: f64, pub size: f64,
    pub visible: bool,
    pub draggable: bool, pub dragging: bool,
    pub costume: usize,
    pub fx: [f64; 7],
    pub rot: u8,
    pub volume: f64, pub pitch: f64, pub pan: f64,
    pub pen: Pen,
    pub say: Option<Say>,
    instrument: f64,
    edge: Vec<u8>,
    live: Vec<u64>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Wait { Frame, Time(f64), Sound(u64), Answer }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Status { Run, Tick, Wait(Wait), Done }

struct Frame { ret: u32, base: u32, warp: bool, proc: u32, depth: u8, value: bool }
#[derive(Default)]
struct State { pc: u32, stack: Vec<Value>, frames: Vec<Frame>, base: usize, warp: bool, time: f64, started: Vec<u64>, say: u64 }
struct Slot { id: u64, target: usize, script: u32, status: Status, state: Option<Box<State>> }

pub enum PenOp { Clear, Line { color: [f32; 4], size: f64, from: (f64, f64), to: (f64, f64) }, Stamp { skin: usize, pose: Pose } }

pub enum MonitorKind { Var(usize, usize), List(usize, usize), Block(usize, String, String) }
pub struct Monitor { pub kind: MonitorKind, pub label: String, pub mode: u8, pub x: f64, pub y: f64, pub w: f64, pub h: f64, pub visible: bool, pub min: f64, pub max: f64, pub scroll: usize, pub color: &'static str }

pub struct Question { pub text: String, thread: u64, target: usize, pub spoken: bool }

pub struct Clock { start: Instant, pub fake: Option<f64>, wall: f64 }
impl Clock {
    pub fn ms(&self) -> f64 { match self.fake { Some(t) => t, None => self.start.elapsed().as_secs_f64() * 1000.0 } }
}

pub struct Vm {
    pub set: Settings,
    pub sprites: Vec<Rc<SpriteRt>>,
    pub targets: Vec<Target>,
    pub layers: Vec<usize>,
    pub skins: Skins,
    pub audio: Audio,
    threads: Vec<Slot>,
    pub clones: usize,
    dead: Vec<usize>,
    free: Vec<usize>,
    pool: Vec<Box<State>>,
    next_id: u64,
    msgs: FxHashMap<String, u32>,
    pub redraw: bool,
    pub clock: Clock,
    timer0: f64,
    pub mouse: (f64, f64, bool),
    pub keys: Vec<String>,
    pub answer: Value,
    pub questions: Vec<Question>,
    pub pen_ops: Vec<PenOp>,
    pub monitors: Vec<Monitor>,
    counter: f64,
    tempo: f64,
    rng: u64,
    stop: bool,
    drag: Option<(usize, f64, f64)>, pressed: Option<(f64, f64)>,
    pub unknown: BTreeSet<String>,
    pub max_threads: usize,
}

fn hat_key(k: &HatKind) -> String {
    match k {
        HatKind::Flag => "f".into(), HatKind::Key(k) => format!("k{k}"), HatKind::Clicked => "c".into(), HatKind::StageClicked => "s".into(),
        HatKind::Backdrop(b) => format!("b{b}"), HatKind::Broadcast(b) => format!("m{b}"), HatKind::CloneStart => "n".into(), HatKind::Greater(_) => "g".into(), HatKind::Touching => "t".into(),
    }
}

impl Vm {
    pub fn new(p: Project, set: Settings, audio: Audio, clock_fake: bool) -> Vm {
        let mut skins = Skins::default();
        let mut stage = Scope::default();
        let mut unknown = BTreeSet::new();
        let mut names = HashSet::new();
        for s in &p.sprites { for c in &s.costumes { names.insert(c.name.clone()); } for c in &s.sounds { names.insert(c.name.clone()); } }
        let mut sprites_in: Vec<Sprite> = p.sprites;
        let mut msgs: FxHashMap<String, u32> = FxHashMap::default();
        for s in sprites_in.iter_mut().filter(|s| s.is_stage) {
            for (id, n, v) in s.vars.drain(..) { stage.add_var(&id, &n, v); }
            for (id, n, v) in s.lists.drain(..) { stage.add_list(&id, &n, v); }
        }
        let mut order: Vec<(f64, usize)> = vec![];
        let mut sprites = vec![];
        let mut targets = vec![];
        let mut tempo = 60.0;
        let mut codes = vec![];
        let mut audio = audio;
        for (i, s) in sprites_in.iter_mut().enumerate() {
            let mut local = Scope::default();
            for (id, n, v) in s.vars.drain(..) { local.add_var(&id, &n, v); }
            for (id, n, v) in s.lists.drain(..) { local.add_list(&id, &n, v); }
            let code = Compiler::new(&s.blocks, &local, &mut stage, s.is_stage, &names, &mut unknown).run();
            for h in &code.hats { let n = msgs.len() as u32; msgs.entry(hat_key(&h.kind)).or_insert(n); }
            codes.push((code, local));
            order.push((if s.is_stage { -1.0 } else { s.layer }, i));
        }
        for (s, (code, local)) in sprites_in.iter().zip(codes) {
            if s.is_stage { tempo = s.tempo; }
            let mut bc = vec![vec![]; msgs.len()];
            for (i, h) in code.hats.iter().enumerate() { bc[msgs[&hat_key(&h.kind)] as usize].push(i as u32); }
            let mut costume_names = FxHashMap::default();
            for (i, c) in s.costumes.iter().enumerate() { costume_names.entry(c.name.clone()).or_insert(i); }
            let mut sounds = FxHashMap::default();
            for (i, c) in s.sounds.iter().enumerate() { sounds.entry(c.name.clone()).or_insert(i); }
            let hats = code.hats.len();
            sprites.push(Rc::new(SpriteRt {
                name: s.name.clone(), code: Rc::new(code), skins: s.costumes.iter().map(|c| skins.add(c.clone())).collect(), costume_names, costume_list: s.costumes.iter().map(|c| c.name.clone()).collect(),
                sounds, sound_ids: s.sounds.iter().map(|x| audio.add(x.data.clone())).collect(), bc, var_names: local.init.iter().map(|v| v.0.clone()).collect(), list_names: local.lists.iter().map(|v| v.0.clone()).collect(),
            }));
            targets.push(Target {
                sprite: sprites.len() - 1, original: true, alive: true, vars: local.init.into_iter().map(|v| v.1).collect(), lists: local.lists.into_iter().map(|v| v.1).collect(),
                x: s.x, y: s.y, dir: s.direction, size: s.size, visible: s.visible, draggable: s.draggable, dragging: false, costume: s.costume.min(s.costumes.len() - 1), fx: [0.0; 7],
                rot: match s.rotation.as_str() { "left-right" => 1, "don't rotate" => 2, _ => 0 }, volume: s.volume, pitch: 0.0, pan: 0.0,
                pen: Pen { down: false, hue: 66.66, sat: 100.0, bri: 100.0, alpha: 0.0, shade: 50.0, size: 1.0 }, say: None, instrument: 0.0, edge: vec![0; hats], live: vec![0; hats],
            });
        }
        // The stage is always the first target, and it owns the global variables.
        let si = sprites_in.iter().position(|s| s.is_stage).unwrap_or(0);
        assert!(si == 0, "the first sprite must be the stage");
        targets[0].vars = stage.init.iter().map(|v| v.1.clone()).collect();
        let stage_names: Vec<String> = stage.init.iter().map(|v| v.0.clone()).collect();
        let stage_lists: Vec<String> = stage.lists.iter().map(|v| v.0.clone()).collect();
        targets[0].lists = stage.lists.into_iter().map(|v| v.1).collect();
        { let r = Rc::get_mut(&mut sprites[0]).unwrap(); r.var_names = stage_names; r.list_names = stage_lists; }
        order.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let wall = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64() * 1000.0).unwrap_or(0.0);
        let mut vm = Vm {
            set, sprites, targets, layers: order.into_iter().map(|o| o.1).collect(), skins, audio, threads: vec![], clones: 0, dead: vec![], free: vec![], pool: vec![], next_id: 1, msgs, redraw: true,
            clock: Clock { start: Instant::now(), fake: if clock_fake { Some(0.0) } else { None }, wall }, timer0: 0.0, mouse: (0.0, 0.0, false), keys: vec![], answer: Value::empty(), questions: vec![], pen_ops: vec![],
            monitors: vec![], counter: 0.0, tempo, rng: 0x9E3779B97F4A7C15 ^ (wall as u64), stop: false, drag: None, pressed: None, unknown, max_threads: 0,
        };
        vm.read_monitors(&p.monitors);
        vm
    }

    fn read_monitors(&mut self, list: &[Json]) {
        for m in list {
            let g = |k: &str| m.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let t = |k: &str| m.get(k).and_then(|v| v.as_str()).unwrap_or("");
            let sprite = t("spriteName");
            let ti = if sprite.is_empty() { 0 } else { match self.sprites.iter().position(|s| s.name == sprite) { Some(i) => i, None => continue } };
            let op = t("opcode");
            let par = |k: &str| m["params"][k].as_str().unwrap_or("").to_string();
            let (kind, label, color) = match op {
                "data_variable" => { let n = par("VARIABLE"); match self.sprites[ti].var_names.iter().position(|v| *v == n) { Some(i) => (MonitorKind::Var(ti, i), n, "#FF8C1A"), None => continue } }
                "data_listcontents" => { let n = par("LIST"); match self.sprites[ti].list_names.iter().position(|v| *v == n) { Some(i) => (MonitorKind::List(ti, i), n, "#FC662C"), None => continue } }
                _ => {
                    let p = m["params"].as_object().and_then(|o| o.values().next()).and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let (l, c) = match op {
                        "motion_xposition" => ("x position", "#4C97FF"), "motion_yposition" => ("y position", "#4C97FF"), "motion_direction" => ("direction", "#4C97FF"), "looks_size" => ("size", "#9966FF"),
                        "looks_costumenumbername" => ("costume", "#9966FF"), "looks_backdropnumbername" => ("backdrop", "#9966FF"), "sound_volume" => ("volume", "#CF63CF"), "sensing_answer" => ("answer", "#5CB1D6"),
                        "sensing_timer" => ("timer", "#5CB1D6"), "sensing_loudness" => ("loudness", "#5CB1D6"), "sensing_username" => ("username", "#5CB1D6"), "music_getTempo" => ("tempo", "#0FBD8C"), "sensing_current" => ("", "#5CB1D6"), _ => continue,
                    };
                    (MonitorKind::Block(ti, op.into(), p.clone()), if op == "sensing_current" { p.to_lowercase() } else if p.is_empty() { l.into() } else { format!("{l} {p}") }, c)
                }
            };
            let label = if sprite.is_empty() { label } else { format!("{sprite}: {label}") };
            self.monitors.push(Monitor { kind, label, mode: match t("mode") { "large" => 1, "slider" => 2, _ => 0 }, x: g("x"), y: g("y"), w: g("width"), h: g("height"), visible: m["visible"].as_bool().unwrap_or(false), min: g("sliderMin"), max: if m.get("sliderMax").is_some() { g("sliderMax") } else { 100.0 }, scroll: 0, color });
        }
    }
    pub fn monitor_value(&mut self, i: usize) -> Value {
        let (ti, op, p) = match &self.monitors[i].kind { MonitorKind::Var(t, v) => return self.targets[*t].vars[*v].clone(), MonitorKind::List(..) => return Value::empty(), MonitorKind::Block(t, o, p) => (*t, o.clone(), p.clone()) };
        let t = &self.targets[ti];
        match op.as_str() {
            "motion_xposition" => Value::Num(precise(t.x)), "motion_yposition" => Value::Num(precise(t.y)), "motion_direction" => Value::Num(t.dir), "looks_size" => Value::Num(js_round(t.size)), "sound_volume" => Value::Num(t.volume),
            "looks_costumenumbername" => if p == "number" { Value::Num(t.costume as f64 + 1.0) } else { Value::text(self.sprites[ti].costume_list[t.costume].clone()) },
            "looks_backdropnumbername" => { let c = self.targets[0].costume; if p == "number" { Value::Num(c as f64 + 1.0) } else { Value::text(self.sprites[0].costume_list[c].clone()) } }
            "sensing_answer" => self.answer.clone(), "sensing_timer" => Value::Num((self.timer() * 10.0).round() / 10.0), "sensing_loudness" => Value::Num(-1.0), "sensing_username" => Value::text(self.set.username.clone()), "music_getTempo" => Value::Num(self.tempo),
            "sensing_current" => { let i = ["year", "month", "date", "dayofweek", "hour", "minute", "second"].iter().position(|x| x.eq_ignore_ascii_case(&p)).unwrap_or(9); Value::Num(self.date(i as u8)) }
            _ => Value::empty(),
        }
    }

    pub fn random(&mut self) -> f64 {
        self.rng ^= self.rng << 13; self.rng ^= self.rng >> 7; self.rng ^= self.rng << 17;
        (self.rng >> 11) as f64 / (1u64 << 53) as f64
    }
    fn timer(&self) -> f64 { (self.clock.ms() - self.timer0) / 1000.0 }
    fn date(&self, what: u8) -> f64 {
        use chrono::{Datelike, Local, TimeZone, Timelike};
        let Some(d) = Local.timestamp_millis_opt((self.clock.wall + self.clock.ms()) as i64).single() else { return 0.0 };
        match what { 0 => d.year() as f64, 1 => d.month() as f64, 2 => d.day() as f64, 3 => d.weekday().num_days_from_sunday() as f64 + 1.0, 4 => d.hour() as f64, 5 => d.minute() as f64, 6 => d.second() as f64, _ => 0.0 }
    }
    fn days(&self) -> f64 {
        use chrono::{Local, Offset, TimeZone};
        let now = self.clock.wall + self.clock.ms();
        let off = Local.timestamp_millis_opt(now as i64).single().map(|d| d.offset().fix().local_minus_utc()).unwrap_or(0) as f64 * 1000.0;
        (now + off - 946684800000.0) / 86400000.0
    }

    // ------------------------------------------------------------------ starting and stopping
    pub fn green_flag(&mut self) {
        self.stop_all();
        self.timer0 = self.clock.ms();
        for t in &mut self.targets { t.edge.iter_mut().for_each(|e| *e = 0); }
        self.hats("f", None, true);
    }
    pub fn stop_all(&mut self) {
        for i in 0..self.targets.len() {
            if !self.targets[i].alive { continue; }
            let t = &mut self.targets[i];
            t.fx = [0.0; 7]; t.pitch = 0.0; t.pan = 0.0; t.say = None;
            if !t.original { self.dispose(i); }
        }
        for s in &mut self.threads { s.status = Status::Done; s.state = None; }
        self.questions.clear();
        self.audio.stop_all();
        self.redraw = true;
        self.stop = true;
    }
    fn dispose(&mut self, i: usize) {
        self.kill_threads(i, 0);
        let t = &mut self.targets[i];
        if !t.alive { return; }
        t.alive = false; t.vars.clear(); t.lists.clear(); t.say = None;
        if t.visible { self.redraw = true; }
        self.clones -= 1;
        self.dead.push(i);
        self.layers.retain(|l| *l != i);
    }
    fn kill_threads(&mut self, target: usize, except: u64) {
        for s in &mut self.threads {
            if s.target == target && s.id != except && s.status != Status::Done {
                if let Status::Wait(Wait::Sound(v)) = s.status { self.audio.stop_voice(v); }
                s.status = Status::Done; s.state = None;
            }
        }
        if self.questions.iter().any(|q| q.target == target && q.thread != except) {
            self.questions.retain(|q| q.target != target || q.thread == except);
            if except == 0 { self.targets[target].say = None; }
            self.show_question();
        }
    }

    /// Starts all scripts below a hat. Returns the ids of the new threads.
    fn hats(&mut self, key: &str, only: Option<usize>, restart: bool) -> Vec<u64> {
        match self.msgs.get(key) { Some(&m) => self.start_msg(m, only, restart), None => vec![] }
    }
    fn start_msg(&mut self, m: u32, only: Option<usize>, restart: bool) -> Vec<u64> {
        let mut out = vec![];
        let mut n = if only.is_some() { 1 } else { self.layers.len() };
        while n > 0 {
            n -= 1;
            let ti = match only { Some(t) => t, None => self.layers[n] };
            let sp = &self.sprites[self.targets[ti].sprite];
            if sp.bc[m as usize].is_empty() { continue; }
            let sp = sp.clone();
            for &script in &sp.bc[m as usize] { if let Some(id) = self.start(ti, script, sp.code.hats[script as usize].start, restart) { out.push(id); } }
        }
        out
    }
    fn start(&mut self, ti: usize, script: u32, pc: u32, restart: bool) -> Option<u64> {
        let old = self.targets[ti].live[script as usize];
        let mut at = None;
        if old != 0 {
            at = self.threads.iter().position(|s| s.id == old);
            if let Some(i) = at { if !restart { if self.threads[i].status != Status::Done { return None; } at = None; } }
        }
        let id = self.next_id;
        self.next_id += 1;
        let mut st = self.pool.pop().unwrap_or_default();
        st.pc = pc; st.stack.clear(); st.frames.clear(); st.base = 0; st.warp = false; st.started.clear();
        let slot = Slot { id, target: ti, script, status: Status::Run, state: Some(st) };
        match at {
            Some(i) => { if let Status::Wait(Wait::Sound(v)) = self.threads[i].status { self.audio.forget_voice(v); } self.threads[i] = slot }
            None => self.threads.push(slot),
        }
        self.targets[ti].live[script as usize] = id;
        Some(id)
    }

    // ------------------------------------------------------------------ one frame
    pub fn step(&mut self) {
        self.stop = false;
        self.sweep();
        let now = self.clock.ms();
        for i in 0..self.threads.len() {
            if let Status::Wait(w) = self.threads[i].status {
                let ready = match w { Wait::Frame => true, Wait::Time(t) => now >= t, Wait::Sound(v) => !self.audio.playing(v, now), Wait::Answer => false };
                if ready { self.wake(i); }
            }
        }
        for (k, touching) in [("g", false), ("t", true)] {
            let Some(&m) = self.msgs.get(k) else { continue };
            for n in (0..self.layers.len()).rev() {
                let ti = self.layers[n];
                let sp = self.sprites[self.targets[ti].sprite].clone();
                for &script in &sp.bc[m as usize] {
                    let live = self.targets[ti].live[script as usize];
                    if live != 0 && self.threads.iter().any(|s| s.id == live && s.status != Status::Done) { continue; }
                    let h = &sp.code.hats[script as usize];
                    let v = self.eval(ti, h.test);
                    let on = match h.kind { HatKind::Greater(timer) => (if timer { self.timer() } else { -1.0 }) > v.num(), _ => touching && v.truthy() };
                    let old = std::mem::replace(&mut self.targets[ti].edge[script as usize], on as u8 + 1);
                    if on && old != 2 { self.start(ti, script, h.start, false); }
                }
            }
        }
        self.redraw = false;
        self.step_threads();
        self.drag_step();
    }
    fn wake(&mut self, i: usize) {
        self.threads[i].status = Status::Run;
        let ti = self.threads[i].target;
        if let Some(st) = &mut self.threads[i].state {
            if st.say != 0 {
                let id = std::mem::take(&mut st.say);
                if self.targets[ti].say.as_ref().map_or(false, |s| s.id == id) { self.targets[ti].say = None; self.redraw = true; }
            }
        }
    }
    /// Removes finished threads and frees deleted clones.
    fn sweep(&mut self) {
        let mut k = 0;
        for i in 0..self.threads.len() {
            if self.threads[i].status == Status::Done {
                let s = &mut self.threads[i];
                if let Some(b) = s.state.take() { if self.pool.len() < 400 { self.pool.push(b); } }
                let (t, sc, id) = (s.target, s.script as usize, s.id);
                let l = &mut self.targets[t].live;
                if sc < l.len() && l[sc] == id { l[sc] = 0; }
            } else {
                if k != i { self.threads.swap(k, i); }
                k += 1;
            }
        }
        self.threads.truncate(k);
    }
    fn step_threads(&mut self) {
        let work = 0.75 * 1000.0 / self.set.fps;
        let t0 = Instant::now();
        let mut first = true;
        let mut active = 1;
        while !self.threads.is_empty() && active > 0 && t0.elapsed().as_secs_f64() * 1000.0 < work && (self.set.turbo || !self.redraw) {
            active = 0;
            let mut stopped = false;
            let mut i = 0;
            while i < self.threads.len() {
                if self.threads[i].status == Status::Done { stopped = true; i += 1; continue; }
                if self.threads[i].status == Status::Tick && first { self.threads[i].status = Status::Run; }
                if self.threads[i].status == Status::Run {
                    self.run(i);
                    if self.stop { break; }
                    if self.threads[i].status == Status::Run { active += 1; }
                }
                if self.threads[i].status == Status::Done { stopped = true; }
                i += 1;
            }
            first = false;
            self.max_threads = self.max_threads.max(self.threads.len());
            if stopped || self.stop { self.sweep(); }
            if self.stop { break; }
        }
        self.sweep();
        while let Some(d) = self.dead.pop() { self.free.push(d); }
    }

    /// Runs one thread until it yields, waits or ends.
    fn run(&mut self, i: usize) {
        let Some(mut st) = self.threads[i].state.take() else { self.threads[i].status = Status::Done; return };
        let (id, ti) = (self.threads[i].id, self.threads[i].target);
        let code = self.sprites[self.targets[ti].sprite].code.clone();
        let r = self.exec(&mut st, &code, ti, id);
        // The list may have changed: the thread can have been restarted or stopped by itself.
        let at = if self.threads.get(i).map_or(false, |s| s.id == id) { Some(i) } else { self.threads.iter().position(|s| s.id == id) };
        match at {
            Some(k) if self.threads[k].status != Status::Done => { self.threads[k].status = r; self.threads[k].state = Some(st); }
            _ => if self.pool.len() < 400 { self.pool.push(st); },
        }
    }
    fn eval(&mut self, ti: usize, pc: u32) -> Value {
        let mut st = Box::<State>::default();
        st.pc = pc;
        let code = self.sprites[self.targets[ti].sprite].code.clone();
        self.exec(&mut st, &code, ti, 0);
        st.stack.pop().unwrap_or(Value::Num(0.0))
    }

    fn exec(&mut self, st: &mut State, code: &Code, me: usize, id: u64) -> Status {
        let ops = &code.ops[..];
        let mut pc = st.pc as usize;
        let mut warp_start: Option<Instant> = None;
        let mut warp_count = 0u32;
        macro_rules! pop { () => { st.stack.pop().unwrap_or(Value::Num(0.0)) }; }
        macro_rules! num { () => { pop!().num() }; }
        macro_rules! push { ($v:expr) => {{ let v = $v; st.stack.push(v); }}; }
        macro_rules! pushn { ($v:expr) => {{ let v = $v; st.stack.push(Value::Num(v)); }}; }
        macro_rules! t { () => { self.targets[me] }; }
        macro_rules! leave { ($s:expr) => {{ st.pc = pc as u32; return $s; }}; }
        macro_rules! list { ($i:expr) => { if $i & STAGE_LIST != 0 { &mut self.targets[0].lists[($i & !STAGE_LIST) as usize] } else { &mut self.targets[me].lists[$i as usize] } }; }
        macro_rules! var { ($i:expr) => { if $i & STAGE_LIST != 0 { &mut self.targets[0].vars[($i & !STAGE_LIST) as usize] } else { &mut self.targets[me].vars[$i as usize] } }; }
        // In warp mode the clock is only read now and then, because that is slow.
        macro_rules! late { ($often:expr) => {{ warp_count += 1; if warp_count >= $often { warp_count = 0; let s = *warp_start.get_or_insert_with(Instant::now); s.elapsed().as_millis() > 500 } else { false } }}; }
        macro_rules! bin { ($f:expr) => {{ let b = num!(); let a = num!(); let r: f64 = $f(a, b); push!(Value::Num(r)); }}; }
        loop {
            let op = ops[pc];
            pc += 1;
            match op {
                Op::Const(i) => push!(code.consts[i as usize].clone()),
                Op::Num(n) => pushn!(n),
                Op::GetG(i) => push!(self.targets[0].vars[i as usize].clone()),
                Op::GetL(i) => push!(t!().vars[i as usize].clone()),
                Op::Param(i) => push!(st.stack[st.base + i as usize].clone()),
                Op::SetG(i) => { let v = pop!(); self.targets[0].vars[i as usize] = v; }
                Op::SetL(i) => { let v = pop!(); t!().vars[i as usize] = v; }
                Op::ChangeG(i) => { let n = num!(); let v = &mut self.targets[0].vars[i as usize]; *v = Value::Num(v.num() + n); }
                Op::ChangeL(i) => { let n = num!(); let v = &mut t!().vars[i as usize]; *v = Value::Num(v.num() + n); }

                Op::Add => bin!(|a, b| a + b),
                Op::Sub => bin!(|a, b| a - b),
                Op::Mul => bin!(|a, b| a * b),
                Op::Div => bin!(|a, b| a / b),
                Op::Mod => bin!(|a: f64, b: f64| { let r = a % b; if r / b < 0.0 { r + b } else { r } }),
                Op::Random => {
                    let b = pop!(); let a = pop!();
                    let (x, y) = (a.num(), b.num());
                    let (lo, hi) = if x <= y { (x, y) } else { (y, x) };
                    let r = if lo == hi { lo } else if a.is_int() && b.is_int() { lo + (self.random() * (hi + 1.0 - lo)).floor() } else { self.random() * (hi - lo) + lo };
                    pushn!(r)
                }
                Op::Lt => { let b = pop!(); let a = pop!(); push!(Value::Bool(compare(&a, &b) < 0.0)) }
                Op::Gt => { let b = pop!(); let a = pop!(); push!(Value::Bool(compare(&a, &b) > 0.0)) }
                Op::Eq => { let b = pop!(); let a = pop!(); push!(Value::Bool(equal(&a, &b))) }
                Op::AndJ(to) => { let a = pop!(); if !a.truthy() { push!(Value::Bool(false)); pc = to as usize; } }
                Op::OrJ(to) => { let a = pop!(); if a.truthy() { push!(Value::Bool(true)); pc = to as usize; } }
                Op::Not => { let a = pop!(); push!(Value::Bool(!a.truthy())) }
                Op::ToBool => { let a = pop!(); push!(Value::Bool(a.truthy())) }
                Op::Join => {
                    let b = pop!(); let a = pop!();
                    let s = a.with_str(|x| b.with_str(|y| { let mut s = String::with_capacity(x.len() + y.len()); s.push_str(x); s.push_str(y); s.into_boxed_str() }));
                    push!(Value::text(s))
                }
                Op::Letter => {
                    let s = pop!(); let n = num!() - 1.0;
                    let r = if n < 0.0 || n >= s.len() as f64 { Value::empty() } else if s.is_ascii() { s.with_str(|t| Value::letter(t.as_bytes()[n as usize])) } else {
                        s.with_str(|t| { let u: Vec<u16> = t.encode_utf16().skip(n as usize).take(1).collect(); Value::text(String::from_utf16_lossy(&u)) }) };
                    push!(r)
                }
                Op::Len => { let s = pop!(); pushn!(s.len() as f64) }
                Op::Contains => { let b = pop!(); let a = pop!(); push!(Value::Bool(a.with_str(|x| b.with_str(|y| x.to_lowercase().contains(&y.to_lowercase()))))) }
                Op::Round => { let n = num!(); pushn!(js_round(n)) }
                Op::Math(k) => { let n = num!(); pushn!(math(k, n)) }

                Op::LItem(i) => { let n = pop!(); let len = list!(i).len(); let k = self.list_index(&n, len); push!(match k { Some(k) => list!(i)[k].clone(), None => Value::empty() }) }
                Op::LLen(i) => { let n = list!(i).len() as f64; pushn!(n) }
                Op::LHas(i) => { let v = pop!(); let b = find(list!(i), &v).is_some(); push!(Value::Bool(b)) }
                Op::LFind(i) => { let v = pop!(); let n = find(list!(i), &v).map_or(0.0, |k| k as f64 + 1.0); pushn!(n) }
                Op::LText(i) => {
                    let l = list!(i);
                    let gap = if l.iter().all(|v| matches!(v, Value::Str(_)) && v.len() == 1 || matches!(v, Value::Num(n) if *n >= 0.0 && *n < 10.0 && n.fract() == 0.0)) { "" } else { " " };
                    let mut s = String::new();
                    for (k, v) in l.iter().enumerate() { if k > 0 { s.push_str(gap); } v.with_str(|x| s.push_str(x)); }
                    push!(Value::text(s))
                }
                Op::LAdd(i) => { let v = pop!(); let l = list!(i); if l.len() < 200000 { l.push(v); } }
                Op::LDel(i) => {
                    let n = pop!();
                    if matches!(&n, Value::Str(s) if &*s.s == "all") { list!(i).clear(); } else { let len = list!(i).len(); if let Some(k) = self.list_index(&n, len) { list!(i).remove(k); } }
                }
                Op::LClear(i) => list!(i).clear(),
                Op::LInsert(i) => { let n = pop!(); let v = pop!(); let len = list!(i).len() + 1; if let Some(k) = self.list_index(&n, len) { let l = list!(i); if k < 200000 { l.insert(k, v); l.truncate(200000); } } }
                Op::LSet(i) => { let v = pop!(); let n = pop!(); let len = list!(i).len(); if let Some(k) = self.list_index(&n, len) { list!(i)[k] = v; } }

                Op::Jmp(to) => pc = to as usize,
                Op::JmpFalse(to) => { let c = pop!(); if !c.truthy() { pc = to as usize; } }
                Op::LoopEnd(to) => { pc = to as usize; if !st.warp || late!(500) { leave!(Status::Run) } }
                Op::RepInit => { let n = js_round(num!()); pushn!(n) }
                Op::RepTest(to) => {
                    let go = match st.stack.last_mut() { Some(Value::Num(n)) => { *n -= 1.0; *n >= 0.0 } _ => false };
                    if !go { st.stack.pop(); pc = to as usize; }
                }
                Op::ForTest(v, to) => {
                    let max = num!();
                    let n = match st.stack.last_mut() { Some(Value::Num(n)) => { if *n < max { *n += 1.0; Some(*n) } else { None } } _ => None };
                    match n { Some(n) => *var!(v) = Value::Num(n), None => { st.stack.pop(); pc = to as usize; } }
                }
                Op::WaitUntil(to) => { let c = pop!(); if !c.truthy() { pc = to as usize; if !st.warp || late!(1) { leave!(Status::Run) } } }
                Op::Wait => { let s = num!().max(0.0); st.time = self.clock.ms() + s * 1000.0; self.redraw = true; if !st.warp || late!(1) { leave!(Status::Run) } }
                Op::WaitPoll => if self.clock.ms() < st.time { pc -= 1; if !st.warp || self.clock.fake.is_some() || late!(1) { leave!(Status::Run) } },
                Op::Call(p, depth, value) => {
                    let pr = &code.procs[p as usize];
                    let base = st.stack.len() - pr.args as usize;
                    let was = st.warp;
                    let mut stop = false;
                    if was { stop = late!(500); } else if pr.warp { st.warp = true; } else {
                        // a custom block that calls itself yields
                        let mut left = 5 - depth as i32;
                        for f in st.frames.iter().rev() { if left <= 0 { break; } if f.proc == p { stop = true; break; } left -= 1 + f.depth as i32; }
                    }
                    st.frames.push(Frame { ret: pc as u32, base: st.base as u32, warp: was, proc: p, depth, value });
                    st.base = base;
                    pc = pr.start as usize;
                    if stop { leave!(Status::Run) }
                }
                Op::Ret | Op::StopThis => match st.frames.pop() {
                    Some(f) => { st.stack.truncate(st.base); st.base = f.base as usize; st.warp = f.warp; pc = f.ret as usize; if f.value { push!(Value::empty()) } }
                    None => leave!(Status::Done),
                },
                Op::RetVal => {
                    let v = pop!();
                    match st.frames.pop() { Some(f) => { st.stack.truncate(st.base); st.base = f.base as usize; st.warp = f.warp; pc = f.ret as usize; if f.value { push!(v) } } None => leave!(Status::Done) }
                }
                Op::End => leave!(Status::Done),
                Op::StopAll => { self.stop_all(); leave!(Status::Done) }
                Op::StopOther => self.kill_threads(me, id),
                Op::DeleteClone => if !t!().original { self.dispose(me); leave!(Status::Done) },
                Op::Clone => {
                    let n = pop!();
                    let from = n.with_str(|s| if s == "_myself_" { Some(me) } else { self.sprite_named(s) });
                    if let Some(f) = from { self.make_clone(f); }
                }
                Op::Counter => pushn!(self.counter),
                Op::CounterAdd => self.counter += 1.0,
                Op::CounterClear => self.counter = 0.0,

                Op::Bc => { let n = pop!(); if let Some(m) = self.message(&n) { self.start_msg(m, None, true); } }
                Op::BcWait => {
                    let n = pop!();
                    st.started = match self.message(&n) { Some(m) => self.start_msg(m, None, true), None => vec![] };
                }
                Op::BackdropWait => { let v = pop!(); st.started = self.set_backdrop(&v, false); }
                Op::BcPoll => if !st.started.is_empty() {
                    let mut there = false;
                    let mut all_wait = true;
                    for s in &self.threads { if st.started.contains(&s.id) { there = true; if s.status == Status::Run { all_wait = false; } } }
                    if there { pc -= 1; if all_wait { leave!(Status::Tick) } else if !st.warp || late!(1) { leave!(Status::Run) } } else { st.started.clear(); }
                },

                Op::GotoXY => { let y = num!(); let x = num!(); self.go(me, x, y) }
                Op::SetX => { let x = num!(); let y = t!().y; self.go(me, x, y) }
                Op::SetY => { let y = num!(); let x = t!().x; self.go(me, x, y) }
                Op::ChangeX => { let x = num!() + t!().x; let y = t!().y; self.go(me, x, y) }
                Op::ChangeY => { let y = num!() + t!().y; let x = t!().x; self.go(me, x, y) }
                Op::Move => { let n = num!(); let r = (90.0 - t!().dir).to_radians(); let (x, y) = (t!().x + n * r.cos(), t!().y + n * r.sin()); self.go(me, x, y) }
                Op::Turn(right) => { let n = num!(); let d = t!().dir; self.point(me, if right { d + n } else { d - n }) }
                Op::Point => { let n = num!(); self.point(me, n) }
                Op::PointTo => {
                    let n = pop!();
                    if n.with_str(|s| s == "_random_") { let r = self.random(); self.point(me, js_round(r * 360.0) - 180.0) }
                    else if let Some((x, y)) = self.place(&n) { let d = 90.0 - (y - t!().y).atan2(x - t!().x).to_degrees(); self.point(me, d) }
                }
                Op::GotoT => { let n = pop!(); if let Some((x, y)) = self.place(&n) { self.go(me, x, y) } }
                Op::Glide | Op::GlideTo => {
                    let (x, y) = if let Op::Glide = op { let y = num!(); (num!(), y) } else { let n = pop!(); match self.place(&n) { Some(p) => p, None => { st.stack.pop(); pc += 1; continue } } };
                    let s = num!();
                    if s <= 0.0 { self.go(me, x, y); pc += 1; } else {
                        let now = self.clock.ms();
                        for v in [now, s * 1000.0, t!().x, t!().y, x, y] { pushn!(v) }
                        if !st.warp || late!(1) { leave!(Status::Run) }
                    }
                }
                Op::GlidePoll => {
                    let n = st.stack.len();
                    let v: Vec<f64> = st.stack[n - 6..].iter().map(|v| v.num()).collect();
                    let k = (self.clock.ms() - v[0]) / v[1];
                    if k < 1.0 { self.go(me, v[2] + k * (v[4] - v[2]), v[3] + k * (v[5] - v[3])); pc -= 1; if !st.warp || self.clock.fake.is_some() || late!(1) { leave!(Status::Run) } }
                    else { self.go(me, v[4], v[5]); st.stack.truncate(n - 6); }
                }
                Op::Bounce => self.bounce(me),
                Op::RotStyle(s) => { t!().rot = s; self.changed(me) }

                Op::Costume => { let v = pop!(); self.set_costume_value(me, &v) }
                Op::NextCostume => { let c = t!().costume as f64 + 1.0; self.set_costume(me, c) }
                Op::Backdrop => { let v = pop!(); self.set_backdrop(&v, false); }
                Op::NextBackdrop => { let v = Value::Num(self.targets[0].costume as f64 + 1.0); self.set_backdrop(&v, true); }
                Op::Show => if me != 0 { t!().visible = true; self.redraw = true; },
                Op::Hide => if me != 0 { t!().visible = false; },
                Op::SetSize => { let n = num!(); self.set_size(me, n) }
                Op::ChangeSize => { let n = num!() + t!().size; self.set_size(me, n) }
                Op::SetFx(k) => { let n = num!(); self.set_fx(me, k, n) }
                Op::ChangeFx(k) => { let n = num!(); if (k as usize) < 7 { let v = n + t!().fx[k as usize]; self.set_fx(me, k, v) } }
                Op::ClearFx => { t!().fx = [0.0; 7]; self.changed(me) }
                Op::Front => self.layer_to(me, usize::MAX),
                Op::Back => self.layer_to(me, 1),
                Op::Layer(fwd) => { let n = num!(); self.layer_by(me, if fwd { n } else { -n }) }
                Op::Say(think) => { let v = pop!(); self.say(me, &v, think); }
                Op::SayFor(think) => { let s = num!(); let v = pop!(); st.say = self.say(me, &v, think); leave!(Status::Wait(Wait::Time(self.clock.ms() + s * 1000.0))) }

                Op::Play => { let v = pop!(); self.play(me, &v); }
                Op::PlayWait => { let v = pop!(); if let Some(v) = self.play(me, &v) { leave!(Status::Wait(Wait::Sound(v))) } }
                Op::StopSounds => self.audio.stop_all(),
                Op::SndFx(k) | Op::SndFxBy(k) => {
                    let mut n = num!();
                    let t = &mut t!();
                    let (r, lim) = if k == 1 { (&mut t.pan, 100.0) } else { (&mut t.pitch, 360.0) };
                    if let Op::SndFxBy(_) = op { n += *r; }
                    *r = if self.set.limits { n.clamp(-lim, lim) } else { n };
                    self.sound_changed(me);
                    if self.set.limits { leave!(Status::Wait(Wait::Frame)) }
                }
                Op::SndClear => { t!().pan = 0.0; t!().pitch = 0.0; self.sound_changed(me) }
                Op::Vol | Op::VolBy => {
                    let mut n = num!();
                    if let Op::VolBy = op { n += t!().volume; }
                    t!().volume = n.clamp(0.0, 100.0);
                    self.sound_changed(me);
                    if self.set.limits { leave!(Status::Wait(Wait::Frame)) }
                }

                Op::X => pushn!(precise(t!().x)),
                Op::Y => pushn!(precise(t!().y)),
                Op::Dir => pushn!(t!().dir),
                Op::Size => pushn!(js_round(t!().size)),
                Op::CostumeNum => pushn!(t!().costume as f64 + 1.0),
                Op::CostumeName => push!(self.costume_name(me)),
                Op::BackdropNum => pushn!(self.targets[0].costume as f64 + 1.0),
                Op::BackdropName => push!(self.costume_name(0)),
                Op::Volume => pushn!(t!().volume),
                Op::Touching => { let n = pop!(); let b = n.with_str(|s| self.touching(me, s)); push!(Value::Bool(b)) }
                Op::TouchColor => { let c = color(&pop!()); let b = self.touching_color(me, c, None); push!(Value::Bool(b)) }
                Op::ColorTouch => { let c = color(&pop!()); let m = color(&pop!()); let b = self.touching_color(me, c, Some(m)); push!(Value::Bool(b)) }
                Op::Dist => { let n = pop!(); let d = if me == 0 { 10000.0 } else { match self.place(&n) { Some((x, y)) => (t!().x - x).hypot(t!().y - y), None => 10000.0 } }; pushn!(d) }
                Op::MouseX => pushn!(self.mouse.0),
                Op::MouseY => pushn!(self.mouse.1),
                Op::MouseDown => push!(Value::Bool(self.mouse.2)),
                Op::Key => { let k = pop!(); push!(Value::Bool(self.key_down(&k))) }
                Op::Answer => push!(self.answer.clone()),
                Op::Timer => pushn!(self.timer()),
                Op::ResetTimer => self.timer0 = self.clock.ms(),
                Op::Of(i) => { let o = pop!(); let v = self.property(&code.consts[i as usize], &o); push!(v) }
                Op::Current(k) => pushn!(self.date(k)),
                Op::Days => pushn!(self.days()),
                Op::Loud => pushn!(-1.0),
                Op::User => push!(Value::text(self.set.username.clone())),
                Op::DragMode(b) => t!().draggable = b,
                Op::Ask => {
                    let q = pop!().string();
                    let first = self.questions.is_empty();
                    let spoken = t!().visible && me != 0;
                    self.questions.push(Question { text: q, thread: id, target: me, spoken });
                    if first { self.show_question(); }
                    leave!(Status::Wait(Wait::Answer))
                }

                Op::PenClear => { self.pen_ops.clear(); self.pen_ops.push(PenOp::Clear); self.redraw = true; }
                Op::Stamp => { let t = &t!(); let skin = self.sprites[t.sprite].skins[t.costume]; let pose = self.pose(me); self.pen_ops.push(PenOp::Stamp { skin, pose }); self.redraw = true; }
                Op::PenDown => { t!().pen.down = true; let p = (t!().x, t!().y); self.pen_line(me, p, p) }
                Op::PenUp => t!().pen.down = false,
                Op::PenColor => { let c = color_alpha(&pop!()); let (h, s, v) = rgb_hsv(c); let p = &mut t!().pen; p.hue = h * 100.0; p.sat = s * 100.0; p.bri = v * 100.0; p.alpha = 100.0 * (1.0 - c[3] as f64 / 255.0); p.shade = p.bri / 2.0; }
                Op::PenParam(by) => {
                    let n = num!(); let k = pop!();
                    let p = &mut t!().pen;
                    let set = |v: &mut f64, wrap: bool| { let x = if by { *v + n } else { n }; *v = if wrap { x - (x / 101.0).floor() * 101.0 } else { x.clamp(0.0, 100.0) }; };
                    k.with_str(|k| match k { "color" => set(&mut p.hue, true), "saturation" => set(&mut p.sat, false), "brightness" => set(&mut p.bri, false), "transparency" => set(&mut p.alpha, false), _ => {} })
                }
                Op::PenSize => { let n = num!(); t!().pen.size = self.pen_size(n) }
                Op::PenSizeBy => { let n = num!() + t!().pen.size; t!().pen.size = self.pen_size(n) }
                Op::PenShade(by) => { let n = num!(); let p = &mut t!().pen; let x = if by { p.shade + n } else { n }; p.shade = x.rem_euclid(200.0); legacy_shade(p) }
                Op::PenHue(by) => { let n = num!(); let p = &mut t!().pen; p.hue = if by { p.hue + n / 2.0 } else { n / 2.0 }.rem_euclid(101.0); p.alpha = 0.0; legacy_shade(p) }

                Op::Drum => { let b = num!().clamp(0.0, 100.0); let d = num!(); let v = t!().volume; self.audio.drum(d, v); st.time = self.clock.ms() + b * 60000.0 / self.tempo; leave!(Status::Run) }
                Op::Rest => { let b = num!().clamp(0.0, 100.0); st.time = self.clock.ms() + b * 60000.0 / self.tempo; leave!(Status::Run) }
                Op::Note => { let b = num!().clamp(0.0, 100.0); let n = num!().clamp(0.0, 130.0); let ms = b * 60000.0 / self.tempo; let (i, v) = (t!().instrument, t!().volume); self.audio.note(i, n, ms, v); st.time = self.clock.ms() + ms; leave!(Status::Run) }
                Op::Instrument => { let n = js_round(num!()) - 1.0; t!().instrument = n.rem_euclid(21.0) }
                Op::Tempo => self.tempo = num!().clamp(20.0, 500.0),
                Op::TempoBy => self.tempo = (self.tempo + num!()).clamp(20.0, 500.0),
                Op::GetTempo => pushn!(self.tempo),

                Op::VarShow(i, on) => { let k = if i & STAGE_LIST != 0 { (0, (i & !STAGE_LIST) as usize) } else { (t!().sprite, i as usize) }; self.show_monitor(k, false, on) }
                Op::ListShow(i, on) => { let k = if i & STAGE_LIST != 0 { (0, (i & !STAGE_LIST) as usize) } else { (t!().sprite, i as usize) }; self.show_monitor(k, true, on) }
            }
        }
    }

    // ------------------------------------------------------------------ helpers for the blocks
    fn list_index(&mut self, v: &Value, len: usize) -> Option<usize> {
        if let Value::Str(s) = v {
            match &*s.s { "last" => return len.checked_sub(1), "random" | "any" => return if len > 0 { Some((self.random() * len as f64) as usize) } else { None }, "all" => return None, _ => {} }
        }
        let n = v.num().floor();
        if n < 1.0 || n > len as f64 { None } else { Some(n as usize - 1) }
    }
    fn message(&self, n: &Value) -> Option<u32> { n.with_str(|s| { let mut k = String::with_capacity(s.len() + 1); k.push('m'); if s.is_ascii() { k.push_str(s); k[1..].make_ascii_uppercase(); } else { k.push_str(&s.to_uppercase()); } self.msgs.get(&k).copied() }) }
    pub fn sprite_named(&self, n: &str) -> Option<usize> { self.sprites.iter().skip(1).position(|s| s.name == n).map(|i| i + 1) }
    fn place(&mut self, n: &Value) -> Option<(f64, f64)> {
        let n = n.string();
        match n.as_str() {
            "_mouse_" => Some((self.mouse.0, self.mouse.1)),
            "_random_" => { let (a, b) = (self.random(), self.random()); Some((js_round(self.set.width * (a - 0.5)), js_round(self.set.height * (b - 0.5)))) }
            _ => self.sprite_named(&n).map(|i| (self.targets[i].x, self.targets[i].y)),
        }
    }
    fn changed(&mut self, me: usize) { if self.targets[me].visible { self.redraw = true; } }
    pub fn pose(&self, me: usize) -> Pose {
        let t = &self.targets[me];
        let (mut dir, mut sx) = (t.dir, t.size);
        if t.rot == 2 { dir = 90.0; } else if t.rot == 1 { if t.dir < 0.0 { sx = -sx; } dir = 90.0; }
        let (mut x, mut y) = (t.x, t.y);
        if !self.set.smooth { x = js_round(x); y = js_round(y); }
        Pose { x, y, dir, sx, sy: t.size, fx: t.fx }
    }
    pub fn skin(&self, me: usize) -> usize { let t = &self.targets[me]; self.sprites[t.sprite].skins[t.costume] }

    fn go(&mut self, me: usize, x: f64, y: f64) {
        if me == 0 || self.targets[me].dragging { return; }
        self.go_force(me, x, y);
    }
    fn go_force(&mut self, me: usize, mut x: f64, mut y: f64) {
        if self.set.fencing {
            let p = self.pose(me);
            let b = self.skins.bounds(self.skin(me), &p);
            let (dx, dy) = (x - p.x, y - p.y);
            let inset = ((b.1 - b.0).min(b.3 - b.2) / 2.0).floor();
            let sx = self.set.width / 2.0 - inset.min(15.0);
            if b.1 + dx < -sx { x = (p.x - (sx + b.1)).ceil(); } else if b.0 + dx > sx { x = (p.x + (sx - b.0)).floor(); }
            let sy = self.set.height / 2.0 - inset.min(15.0);
            if b.3 + dy < -sy { y = (p.y - (sy + b.3)).ceil(); } else if b.2 + dy > sy { y = (p.y + (sy - b.2)).floor(); }
        }
        let t = &mut self.targets[me];
        let old = (t.x, t.y);
        t.x = x; t.y = y;
        if t.visible { self.redraw = true; }
        if t.pen.down { self.pen_line(me, old, (x, y)); }
    }
    fn point(&mut self, me: usize, d: f64) {
        if me == 0 || !d.is_finite() { return; }
        self.targets[me].dir = wrap(d, -179.0, 180.0);
        self.changed(me);
    }
    fn set_size(&mut self, me: usize, n: f64) {
        if me == 0 { return; }
        let mut k = n / 100.0;
        if self.set.limits {
            let (w, h) = self.skins.size(self.skin(me));
            let lo = 1f64.min((5.0 / w).max(5.0 / h));
            let hi = (1.5 * self.set.width / w).min(1.5 * self.set.height / h);
            k = k.max(lo).min(hi);
        } else { k = k.max(0.0); }
        self.targets[me].size = k * 100.0;
        self.changed(me);
    }
    fn set_costume(&mut self, me: usize, i: f64) {
        let n = self.sprites[self.targets[me].sprite].skins.len() as f64;
        let mut i = js_round(i);
        if !i.is_finite() { i = 0.0; }
        self.targets[me].costume = i.rem_euclid(n) as usize;
        self.changed(me);
    }
    fn set_costume_value(&mut self, me: usize, v: &Value) {
        let s = match v { Value::Num(n) => return self.set_costume(me, n - 1.0), Value::Str(s) => &*s.s, Value::Bool(b) => if *b { "true" } else { "false" } };
        let sp = &self.sprites[self.targets[me].sprite];
        let c = self.targets[me].costume as f64;
        if let Some(i) = sp.costume_names.get(s) { let i = *i as f64; self.set_costume(me, i) }
        else if s == "next costume" { self.set_costume(me, c + 1.0) }
        else if s == "previous costume" { self.set_costume(me, c - 1.0) }
        else if !v.is_nan_text() { self.set_costume(me, v.num() - 1.0) }
    }
    fn set_backdrop(&mut self, v: &Value, zero: bool) -> Vec<u64> {
        let off = if zero { 0.0 } else { 1.0 };
        let n = self.sprites[0].skins.len();
        let c = self.targets[0].costume as f64;
        match v {
            Value::Num(i) => self.set_costume(0, i - off),
            _ => {
                let s = v.string();
                if let Some(i) = self.sprites[0].costume_names.get(&s) { let i = *i as f64; self.set_costume(0, i) }
                else if s == "next backdrop" { self.set_costume(0, c + 1.0) }
                else if s == "previous backdrop" { self.set_costume(0, c - 1.0) }
                else if s == "random backdrop" { if n > 1 { let mut r = (self.random() * (n - 1) as f64).floor(); if r >= c { r += 1.0; } self.set_costume(0, r) } }
                else if !v.is_nan_text() { self.set_costume(0, v.num() - off) }
            }
        }
        let k = format!("b{}", self.sprites[0].costume_list[self.targets[0].costume].to_uppercase());
        self.hats(&k, None, true)
    }
    fn costume_name(&self, me: usize) -> Value { let t = &self.targets[me]; Value::text(self.sprites[t.sprite].costume_list[t.costume].clone()) }
    fn set_fx(&mut self, me: usize, k: u8, v: f64) {
        if k as usize >= EFFECTS.len() { return; }
        let v = match k { 6 => v.clamp(0.0, 100.0), 5 => v.clamp(-100.0, 100.0), _ => v };
        self.targets[me].fx[k as usize] = v;
        self.changed(me);
    }
    fn layer_to(&mut self, me: usize, to: usize) {
        if me == 0 { return; }
        let Some(i) = self.layers.iter().rposition(|l| *l == me) else { return };
        self.layers.remove(i);
        let to = to.clamp(1, self.layers.len());
        self.layers.insert(to, me);
        self.redraw = true;
    }
    fn layer_by(&mut self, me: usize, n: f64) {
        if me == 0 || n.is_nan() { return; }
        let Some(i) = self.layers.iter().rposition(|l| *l == me) else { return };
        let to = (i as f64 + n).trunc().clamp(1.0, 1e9) as usize;
        self.layer_to(me, to);
    }
    fn make_clone(&mut self, from: usize) {
        if from == 0 || self.clones >= self.set.max_clones || !self.targets[from].alive { return; }
        let t = &self.targets[from];
        let n = Target {
            sprite: t.sprite, original: false, alive: true, vars: t.vars.clone(), lists: t.lists.clone(), x: t.x, y: t.y, dir: t.dir, size: t.size, visible: t.visible, draggable: t.draggable, dragging: false, costume: t.costume,
            fx: t.fx, rot: t.rot, volume: 100.0, pitch: t.pitch, pan: t.pan, pen: t.pen.clone(), say: None, instrument: t.instrument, edge: t.edge.clone(), live: vec![0; t.live.len()],
        };
        self.clones += 1;
        let i = match self.free.pop() { Some(i) => { self.targets[i] = n; i } None => { self.targets.push(n); self.targets.len() - 1 } };
        // a clone appears right behind the sprite it was made from
        let at = self.layers.iter().rposition(|l| *l == from).unwrap_or(1).max(1);
        self.layers.insert(at, i);
        if self.targets[i].visible { self.redraw = true; }
        self.hats("n", Some(i), false);
    }
    fn say(&mut self, me: usize, v: &Value, think: bool) -> u64 {
        let text = match v { Value::Num(n) if n.abs() >= 0.01 && n.fract() != 0.0 => format!("{n:.2}"), _ => v.string() };
        let text: String = text.chars().take(330).collect();
        self.next_id += 1;
        let (right, order) = self.targets[me].say.as_ref().map_or((true, self.next_id), |s| (s.right, s.order));
        self.targets[me].say = if text.is_empty() { None } else { Some(Say { text, think, id: self.next_id, right, order }) };
        self.redraw = true;
        self.next_id
    }
    fn show_question(&mut self) { if let Some(q) = self.questions.first() { if q.spoken { let (t, v) = (q.target, Value::text(q.text.clone())); self.say(t, &v, false); } } }
    pub fn give_answer(&mut self, a: &str) {
        if self.questions.is_empty() { return; }
        self.answer = line_or_text(a);
        let q = self.questions.remove(0);
        if q.spoken { self.targets[q.target].say = None; }
        if let Some(i) = self.threads.iter().position(|s| s.id == q.thread) { self.threads[i].status = Status::Run; }
        self.show_question();
        self.redraw = true;
    }
    fn play(&mut self, me: usize, v: &Value) -> Option<u64> {
        let t = &self.targets[me];
        let sp = &self.sprites[t.sprite];
        let n = sp.sound_ids.len();
        if n == 0 { return None; }
        let i = v.with_str(|s| sp.sounds.get(s).copied().or_else(|| parse_int(s).map(|k| (k - 1.0).rem_euclid(n as f64) as usize)))?;
        Some(self.audio.play(sp.sound_ids[i], me, t.volume, t.pitch, t.pan, self.clock.ms()))
    }
    fn sound_changed(&mut self, me: usize) { let t = &self.targets[me]; self.audio.change(me, t.volume, t.pitch, t.pan, self.clock.ms()); }
    pub fn key_down(&self, k: &Value) -> bool {
        k.with_str(|s| {
            if s == "any" { return !self.keys.is_empty(); }
            const LONG: [&str; 19] = ["space", "left arrow", "up arrow", "right arrow", "down arrow", "enter", "backspace", "delete", "shift", "caps lock", "scroll lock", "control", "escape", "insert", "home", "end", "page up", "page down", "tab"];
            if LONG.contains(&s) { return self.keys.iter().any(|x| x == s); }
            let c: String = s.chars().take(1).collect::<String>().to_uppercase();
            if c == " " { self.keys.iter().any(|x| x == "space") } else { self.keys.contains(&c) }
        })
    }
    fn property(&self, p: &Value, o: &Value) -> Value {
        let ti = match o.with_str(|s| if s == "_stage_" { Some(0) } else { self.sprite_named(s) }) { Some(t) => t, None => return Value::Num(0.0) };
        let t = &self.targets[ti];
        let sp = &self.sprites[t.sprite];
        p.with_str(|p| {
            match (ti == 0, p) {
                (true, "background #") | (true, "backdrop #") | (false, "costume #") => return Value::Num(t.costume as f64 + 1.0),
                (true, "backdrop name") | (false, "costume name") => return self.costume_name(ti),
                (_, "volume") => return Value::Num(t.volume),
                (false, "x position") => return Value::Num(t.x), (false, "y position") => return Value::Num(t.y), (false, "direction") => return Value::Num(t.dir), (false, "size") => return Value::Num(t.size),
                _ => {}
            }
            match sp.var_names.iter().position(|n| n == p) { Some(i) => t.vars[i].clone(), None => Value::Num(0.0) }
        })
    }
    fn show_monitor(&mut self, k: (usize, usize), list: bool, on: bool) {
        for m in &mut self.monitors { match m.kind { MonitorKind::Var(a, b) if !list && (a, b) == k => { m.visible = on; return; } MonitorKind::List(a, b) if list && (a, b) == k => { m.visible = on; return; } _ => {} } }
        if on {
            let n = self.monitors.iter().filter(|m| m.visible).count() as f64;
            let sp = &self.sprites[k.0];
            let name = if list { &sp.list_names[k.1] } else { &sp.var_names[k.1] };
            let label = if k.0 == 0 { name.clone() } else { format!("{}: {}", sp.name, name) };
            self.monitors.push(Monitor { kind: if list { MonitorKind::List(k.0, k.1) } else { MonitorKind::Var(k.0, k.1) }, label, mode: 0, x: 5.0, y: 5.0 + 26.0 * n, w: 0.0, h: 0.0, visible: true, min: 0.0, max: 100.0, scroll: 0, color: if list { "#FC662C" } else { "#FF8C1A" } });
        }
    }

    fn pen_size(&self, n: f64) -> f64 { n.clamp(1.0, 1200.0) }
    fn pen_line(&mut self, me: usize, from: (f64, f64), to: (f64, f64)) {
        let p = &self.targets[me].pen;
        let c = hsv_rgb(p.hue / 100.0, p.sat / 100.0, p.bri / 100.0);
        self.pen_ops.push(PenOp::Line { color: [c[0] as f32, c[1] as f32, c[2] as f32, (1.0 - p.alpha / 100.0) as f32], size: p.size, from, to });
        self.redraw = true;
    }

    // ------------------------------------------------------------------ touching
    fn touching(&mut self, me: usize, what: &str) -> bool {
        let p = self.pose(me);
        let sk = self.skin(me);
        match what {
            "_mouse_" => self.skins.hit(sk, &p, self.mouse.0, self.mouse.1),
            "_edge_" => { let b = self.skins.tight_bounds(sk, &p); let (w, h) = (self.set.width / 2.0, self.set.height / 2.0); b.0 < -w || b.1 > w || b.2 < -h || b.3 > h }
            _ => {
                if !self.targets[me].visible { return false; }
                let Some(sp) = self.sprite_named(what) else { return false };
                let list: Vec<usize> = (1..self.targets.len()).filter(|&i| { let t = &self.targets[i]; t.alive && t.sprite == sp && t.visible && !t.dragging && i != me }).collect();
                let mine = self.clip(self.skins.bounds(sk, &p));
                for i in list {
                    let q = self.pose(i);
                    let s2 = self.skin(i);
                    let b = self.skins.bounds(s2, &q);
                    let (x0, x1, y0, y1) = (mine.0.max(b.0.floor()), mine.1.min(b.1.ceil()), mine.2.max(b.2.floor()), mine.3.min(b.3.ceil()));
                    if x0 > x1 || y0 > y1 { continue; }
                    let mut x = x0;
                    while x <= x1 { let mut y = y0; while y <= y1 { if self.skins.hit(sk, &p, x, y) && self.skins.hit(s2, &q, x, y) { return true; } y += 1.0; } x += 1.0; }
                }
                false
            }
        }
    }
    fn clip(&self, b: (f64, f64, f64, f64)) -> (f64, f64, f64, f64) { let (w, h) = (self.set.width / 2.0, self.set.height / 2.0); (b.0.floor().max(-w), b.1.ceil().min(w), b.2.floor().max(-h), b.3.ceil().min(h)) }
    fn touching_color(&mut self, me: usize, c: [u8; 3], mask: Option<[u8; 3]>) -> bool {
        let p = self.pose(me);
        let sk = self.skin(me);
        let b = self.clip(self.skins.bounds(sk, &p));
        let mut under: Vec<(usize, Pose, (f64, f64, f64, f64))> = vec![];
        for &l in self.layers.iter().rev() {
            if l == me || !(self.targets[l].visible || l == 0) { continue; }
            let (q, s) = (self.pose(l), self.skin(l));
            let k = self.skins.bounds(s, &q);
            if k.0 <= b.1 && k.1 >= b.0 && k.2 <= b.3 && k.3 >= b.2 { under.push((s, q, k)); }
        }
        let same = |a: [u8; 3], b: [u8; 3]| a[0] & 0xF8 == b[0] & 0xF8 && a[1] & 0xF8 == b[1] & 0xF8 && a[2] & 0xF0 == b[2] & 0xF0;
        let near = |a: [u8; 3], b: [u8; 3]| a[0] & 0xFC == b[0] & 0xFC && a[1] & 0xFC == b[1] & 0xFC && a[2] & 0xFC == b[2] & 0xFC;
        let mut y = b.2;
        while y <= b.3 {
            let mut x = b.0;
            while x <= b.1 {
                let on = match mask { Some(m) => { let s = self.skins.sample(sk, &p, x, y, false); s[3] > 0.0 && near([s[0] as u8, s[1] as u8, s[2] as u8], m) } None => self.skins.hit(sk, &p, x, y) };
                if on {
                    let (mut r, mut left) = ([0f32; 3], 1f32);
                    for (s, q, k) in &under {
                        if x < k.0 || x > k.1 || y < k.2 || y > k.3 { continue; }
                        let v = self.skins.sample(*s, q, x, y, true);
                        for i in 0..3 { r[i] += v[i] * left; }
                        left *= 1.0 - v[3] / 255.0;
                        if left <= 0.0 { break; }
                    }
                    for v in &mut r { *v += 255.0 * left; }
                    if same([r[0] as u8, r[1] as u8, r[2] as u8], c) { return true; }
                }
                x += 1.0;
            }
            y += 1.0;
        }
        false
    }
    fn bounce(&mut self, me: usize) {
        if me == 0 { return; }
        let p = self.pose(me);
        let b = self.skins.tight_bounds(self.skin(me), &p);
        let (w, h) = (self.set.width / 2.0, self.set.height / 2.0);
        let d = [(w + b.0).max(0.0), (h - b.3).max(0.0), (w - b.1).max(0.0), (h + b.2).max(0.0)];
        let mut k = 0;
        for i in 1..4 { if d[i] < d[k] { k = i; } }
        if d[k] > 0.0 { return; }
        let r = (90.0 - self.targets[me].dir).to_radians();
        let (mut dx, mut dy) = (r.cos(), -r.sin());
        match k { 0 => dx = dx.abs().max(0.2), 1 => dy = dy.abs().max(0.2), 2 => dx = -dx.abs().max(0.2), _ => dy = -dy.abs().max(0.2) }
        self.point(me, dy.atan2(dx).to_degrees() + 90.0);
        let b = self.skins.tight_bounds(self.skin(me), &self.pose(me));
        let (mut mx, mut my) = (0.0, 0.0);
        if b.0 < -w { mx += -w - b.0; } if b.1 > w { mx += w - b.1; } if b.3 > h { my += h - b.3; } if b.2 < -h { my += -h - b.2; }
        let (x, y) = (self.targets[me].x + mx, self.targets[me].y + my);
        self.go(me, x, y);
    }

    // ------------------------------------------------------------------ keys and mouse
    pub fn key(&mut self, name: &str, down: bool) {
        if down {
            self.hats(&format!("k{}", name.to_uppercase()), None, false);
            self.hats("kANY", None, false);
            if !self.keys.iter().any(|k| k == name) { self.keys.push(name.into()); }
        } else { self.keys.retain(|k| k != name); }
    }
    /// The mouse wheel presses the up or down arrow, but only for "when key pressed".
    pub fn wheel(&mut self, up: bool) { self.hats(if up { "kUP ARROW" } else { "kDOWN ARROW" }, None, false); }
    pub fn pick(&mut self, x: f64, y: f64) -> usize {
        for n in (1..self.layers.len()).rev() {
            let i = self.layers[n];
            if !self.targets[i].visible || self.targets[i].fx[6] >= 100.0 { continue; }
            let p = self.pose(i);
            let s = self.skin(i);
            let b = self.skins.bounds(s, &p);
            if x >= b.0 && x <= b.1 && y >= b.2 && y <= b.3 && self.skins.hit(s, &p, x, y) { return i; }
        }
        0
    }
    pub fn mouse_move(&mut self, x: f64, y: f64) {
        let (w, h) = (self.set.width / 2.0, self.set.height / 2.0);
        self.mouse.0 = js_round(x.clamp(-w, w)); self.mouse.1 = js_round(y.clamp(-h, h));
    }
    pub fn mouse_button(&mut self, down: bool, inside: bool) {
        if self.mouse.2 == down { return; }
        self.mouse.2 = down;
        if !inside && down { return; }
        let (x, y) = (self.mouse.0, self.mouse.1);
        if down {
            self.pressed = Some((x, y));
            let t = self.pick(x, y);
            if !self.targets[t].draggable { self.click(t); }
            return;
        }
        self.pressed = None;
        // Sprites that can be dragged are clicked when the button goes up, unless they moved
        if let Some((t, ..)) = self.drag.take() { self.targets[t].dragging = false; return; }
        let t = self.pick(x, y);
        if self.targets[t].draggable && inside { self.click(t); }
    }
    fn click(&mut self, t: usize) { self.hats("c", Some(t), true); self.hats("s", Some(t), true); }
    /// Dragging starts when the mouse has moved more than 3 steps with the button down
    fn drag_step(&mut self) {
        if let (Some((x, y)), None) = (self.pressed, self.drag) {
            if (self.mouse.0 - x).hypot(self.mouse.1 - y) > 3.0 {
                self.pressed = None;
                let t = self.pick(x, y);
                if self.targets[t].draggable { self.drag = Some((t, self.targets[t].x - x, self.targets[t].y - y)); self.targets[t].dragging = true; self.layer_to(t, usize::MAX); }
            }
        }
        self.drag_move();
    }
    fn drag_move(&mut self) { if let Some((t, dx, dy)) = self.drag { if self.targets[t].alive { let (x, y) = (self.mouse.0 + dx, self.mouse.1 + dy); self.go_force(t, x, y); } } }

    // ------------------------------------------------------------------ for the settings, the save file and the tests
    pub fn global(&self, n: &str) -> Option<usize> { self.sprites[0].var_names.iter().position(|v| v == n) }
    pub fn global_list(&self, n: &str) -> Option<usize> { self.sprites[0].list_names.iter().position(|v| v == n) }
    pub fn thread_count(&self) -> usize { self.threads.len() }
}

fn line_or_text(s: &str) -> Value { Value::text(s) }
fn precise(n: f64) -> f64 { let r = js_round(n); if (n - r).abs() < 1e-9 { r } else { n } }
fn wrap(n: f64, min: f64, max: f64) -> f64 { let r = max - min + 1.0; n - ((n - min) / r).floor() * r }

fn find(l: &[Value], v: &Value) -> Option<usize> {
    match v {
        Value::Num(n) if !n.is_nan() => l.iter().position(|x| match x { Value::Num(m) => m == n, o => equal(o, v) }),
        _ => l.iter().position(|x| equal(x, v)),
    }
}

fn math(k: u8, n: f64) -> f64 {
    match k {
        0 => n.abs(), 1 => n.floor(), 2 => n.ceil(), 3 => n.sqrt(),
        4 => fixed10((std::f64::consts::PI * n / 180.0).sin()),
        5 => fixed10((std::f64::consts::PI * n / 180.0).cos()),
        6 => { let a = n % 360.0; if a == -270.0 || a == 90.0 { f64::INFINITY } else if a == -90.0 || a == 270.0 { f64::NEG_INFINITY } else { fixed10((std::f64::consts::PI * a / 180.0).tan()) } }
        7 => n.asin() * 180.0 / std::f64::consts::PI, 8 => n.acos() * 180.0 / std::f64::consts::PI, 9 => n.atan() * 180.0 / std::f64::consts::PI,
        10 => n.ln(), 11 => n.ln() / std::f64::consts::LN_10, 12 => n.exp(), 13 => 10f64.powf(n),
        _ => 0.0,
    }
}

pub fn color_alpha(v: &Value) -> [u8; 4] {
    if let Value::Str(s) = v {
        if let Some(h) = s.s.strip_prefix('#') {
            let long: String = if h.len() == 3 { h.chars().flat_map(|c| [c, c]).collect() } else { h.into() };
            if long.len() == 6 { if let Ok(n) = u32::from_str_radix(&long, 16) { return [(n >> 16) as u8, (n >> 8) as u8, n as u8, 255]; } }
            return [0, 0, 0, 255];
        }
    }
    let n = v.num() as i64 as u32;
    let a = (n >> 24) as u8;
    [(n >> 16) as u8, (n >> 8) as u8, n as u8, if a > 0 { a } else { 255 }]
}
fn color(v: &Value) -> [u8; 3] { let c = color_alpha(v); [c[0], c[1], c[2]] }
fn rgb_hsv(c: [u8; 4]) -> (f64, f64, f64) {
    let (r, g, b) = (c[0] as f64 / 255.0, c[1] as f64 / 255.0, c[2] as f64 / 255.0);
    let (x, v) = (r.min(g).min(b), r.max(g).max(b));
    if x == v { return (0.0, 0.0, v); }
    let f = if r == x { g - b } else if g == x { b - r } else { r - g };
    let i = if r == x { 3.0 } else if g == x { 5.0 } else { 1.0 };
    (((i - f / (v - x)) * 60.0).rem_euclid(360.0) / 360.0, (v - x) / v, v)
}
fn hsv_rgb(h: f64, s: f64, v: f64) -> [f64; 3] {
    let h = (h * 360.0).rem_euclid(360.0);
    let (s, v) = (s.clamp(0.0, 1.0), v.clamp(0.0, 1.0));
    let i = (h / 60.0).floor();
    let f = h / 60.0 - i;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    let c = match i as i32 { 0 => [v, t, p], 1 => [q, v, p], 2 => [p, v, t], 3 => [p, q, v], 4 => [t, p, v], _ => [v, p, q] };
    [(c[0] * 255.0).floor() / 255.0, (c[1] * 255.0).floor() / 255.0, (c[2] * 255.0).floor() / 255.0]
}
fn legacy_shade(p: &mut Pen) {
    let c = hsv_rgb(p.hue / 100.0, 1.0, 1.0);
    let s = if p.shade > 100.0 { 200.0 - p.shade } else { p.shade };
    let m = |a: f64, b: f64, k: f64| a * (1.0 - k) + b * k;
    let c = if s < 50.0 { let k = (10.0 + s) / 60.0; [m(0.0, c[0], k), m(0.0, c[1], k), m(0.0, c[2], k)] } else { let k = (s - 50.0) / 60.0; [m(c[0], 1.0, k), m(c[1], 1.0, k), m(c[2], 1.0, k)] };
    let (h, sa, v) = rgb_hsv([(c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8, 255]);
    p.hue = h * 100.0; p.sat = sa * 100.0; p.bri = v * 100.0;
}
