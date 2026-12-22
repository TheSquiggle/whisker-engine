//! Turns the blocks of a sprite into a flat list of instructions for the virtual machine in vm.rs.
use crate::value::{canonical, Value};
use rustc_hash::FxHashMap as HashMap;
use serde_json::{Map, Value as Json};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug)]
pub enum Op {
    // values
    Const(u32), Num(f64), GetG(u32), GetL(u32), Param(u32), SetG(u32), SetL(u32), ChangeG(u32), ChangeL(u32),
    // operators
    Add, Sub, Mul, Div, Mod, Random, Lt, Gt, Eq, AndJ(u32), OrJ(u32), Not, ToBool, Join, Letter, Len, Contains, Round, Math(u8),
    // lists. The highest bit says: belongs to the stage.
    LItem(u32), LLen(u32), LHas(u32), LFind(u32), LText(u32), LAdd(u32), LDel(u32), LClear(u32), LInsert(u32), LSet(u32),
    // control
    Jmp(u32), JmpFalse(u32), LoopEnd(u32), RepInit, RepTest(u32), ForTest(u32, u32), WaitUntil(u32), Wait, WaitPoll, Call(u32, u8, bool), Ret, RetVal, End,
    StopAll, StopThis, StopOther, DeleteClone, Clone, Counter, CounterAdd, CounterClear,
    Bc, BcWait, BcPoll,
    // motion
    GotoXY, SetX, SetY, ChangeX, ChangeY, Move, Turn(bool), Point, PointTo, GotoT, Glide, GlideTo, GlidePoll, Bounce, RotStyle(u8),
    // looks
    Costume, NextCostume, Backdrop, BackdropWait, NextBackdrop, Show, Hide, SetSize, ChangeSize, SetFx(u8), ChangeFx(u8), ClearFx, Front, Back, Layer(bool), Say(bool), SayFor(bool),
    // sound
    Play, PlayWait, StopSounds, SndFx(u8), SndFxBy(u8), SndClear, Vol, VolBy,
    // sensing
    X, Y, Dir, Size, CostumeNum, CostumeName, BackdropNum, BackdropName, Volume, Touching, TouchColor, ColorTouch, Dist, MouseX, MouseY, MouseDown, Key, Answer, Timer, ResetTimer,
    Of(u32), Current(u8), Days, Loud, User, DragMode(bool), Ask,
    // pen
    PenClear, Stamp, PenDown, PenUp, PenColor, PenParam(bool), PenSize, PenSizeBy, PenShade(bool), PenHue(bool),
    // music
    Drum, Rest, Note, Instrument, Tempo, TempoBy, GetTempo,
    // monitors
    VarShow(u32, bool), ListShow(u32, bool),
}

pub const STAGE_LIST: u32 = 1 << 31;

#[derive(Clone, Debug, PartialEq)]
pub enum HatKind { Flag, Key(String), Clicked, StageClicked, Backdrop(String), Broadcast(String), CloneStart, Greater(bool), Touching }

pub struct Hat { pub kind: HatKind, pub start: u32, pub test: u32 }
pub struct Proc { pub start: u32, pub args: u32, pub warp: bool }

#[derive(Default)]
pub struct Code { pub ops: Vec<Op>, pub consts: Vec<Value>, pub hats: Vec<Hat>, pub procs: Vec<Proc> }

/// Names and places of variables and lists.
#[derive(Default)]
pub struct Scope { pub ids: HashMap<String, u32>, pub names: HashMap<String, u32>, pub init: Vec<(String, Value)>, pub list_ids: HashMap<String, u32>, pub list_names: HashMap<String, u32>, pub lists: Vec<(String, Vec<Value>)> }

impl Scope {
    pub fn add_var(&mut self, id: &str, name: &str, v: Value) -> u32 {
        let i = self.init.len() as u32;
        self.init.push((name.into(), v));
        self.ids.insert(id.into(), i);
        self.names.entry(name.into()).or_insert(i);
        i
    }
    pub fn add_list(&mut self, id: &str, name: &str, v: Vec<Value>) -> u32 {
        let i = self.lists.len() as u32;
        self.lists.push((name.into(), v));
        self.list_ids.insert(id.into(), i);
        self.list_names.entry(name.into()).or_insert(i);
        i
    }
}

pub struct Compiler<'a> {
    pub blocks: &'a Map<String, Json>,
    pub code: Code,
    pub local: &'a Scope,
    pub stage: &'a mut Scope,
    pub is_stage: bool,
    /// names of costumes and sounds: these must stay texts, even when they look like numbers
    pub names: &'a HashSet<String>,
    pub unknown: &'a mut std::collections::BTreeSet<String>,
    proc_ids: HashMap<String, u32>,
    proc_args: Vec<(Vec<String>, Vec<String>)>,
    params: Vec<String>,
    consts: HashMap<String, u32>,
    depth: u8,
}

const MATH: [&str; 14] = ["abs", "floor", "ceiling", "sqrt", "sin", "cos", "tan", "asin", "acos", "atan", "ln", "log", "e ^", "10 ^"];
pub const EFFECTS: [&str; 7] = ["color", "fisheye", "whirl", "pixelate", "mosaic", "brightness", "ghost"];

fn strings(j: Option<&Json>) -> Vec<String> {
    let t = j.and_then(|v| v.as_str()).unwrap_or("[]");
    serde_json::from_str::<Vec<Json>>(t).unwrap_or_default().into_iter().map(|v| match v { Json::String(s) => s, o => o.to_string() }).collect()
}

impl<'a> Compiler<'a> {
    pub fn new(blocks: &'a Map<String, Json>, local: &'a Scope, stage: &'a mut Scope, is_stage: bool, names: &'a HashSet<String>, unknown: &'a mut std::collections::BTreeSet<String>) -> Self {
        Compiler { blocks, code: Code::default(), local, stage, is_stage, names, unknown, proc_ids: HashMap::default(), proc_args: vec![], params: vec![], consts: HashMap::default(), depth: 0 }
    }

    pub fn run(mut self) -> Code {
        let blocks = self.blocks;
        let op = |b: &Json| b.get("opcode").and_then(|o| o.as_str()).unwrap_or("").to_string();
        // the custom blocks first, so calls find them
        let mut defs = vec![];
        for b in blocks.values() {
            if op(b) != "procedures_definition" && op(b) != "procedures_definition_return" { continue; }
            let Some(p) = b["inputs"]["custom_block"][1].as_str().and_then(|i| blocks.get(i)) else { continue };
            let m = &p["mutation"];
            let code = m["proccode"].as_str().unwrap_or("").to_string();
            if self.proc_ids.contains_key(&code) { continue; }
            self.proc_ids.insert(code, self.code.procs.len() as u32);
            self.code.procs.push(Proc { start: 0, args: 0, warp: m["warp"].as_str() == Some("true") || m["warp"].as_bool() == Some(true) });
            self.proc_args.push((strings(m.get("argumentids")), strings(m.get("argumentdefaults"))));
            defs.push((b, strings(m.get("argumentnames"))));
        }
        for (i, (b, names)) in defs.into_iter().enumerate() {
            self.code.procs[i].start = self.here();
            self.code.procs[i].args = self.proc_args[i].0.len() as u32;
            self.params = names;
            self.stack(b.get("next"));
            self.emit(Op::Ret);
            self.params = vec![];
        }
        for b in blocks.values() {
            if b.get("topLevel").and_then(|t| t.as_bool()) != Some(true) { continue; }
            let field = |n: &str| b["fields"][n][0].as_str().unwrap_or("").to_uppercase();
            let kind = match op(b).as_str() {
                "event_whenflagclicked" => HatKind::Flag,
                "event_whenkeypressed" => HatKind::Key(field("KEY_OPTION")),
                "event_whenthisspriteclicked" => HatKind::Clicked,
                "event_whenstageclicked" => HatKind::StageClicked,
                "event_whenbackdropswitchesto" => HatKind::Backdrop(field("BACKDROP")),
                "event_whenbroadcastreceived" => HatKind::Broadcast(field("BROADCAST_OPTION")),
                "control_start_as_clone" => HatKind::CloneStart,
                "event_whengreaterthan" => HatKind::Greater(field("WHENGREATERTHANMENU") == "TIMER"),
                "event_whentouchingobject" => HatKind::Touching,
                _ => continue,
            };
            let mut test = 0;
            if matches!(kind, HatKind::Greater(_)) { test = self.here(); self.input(b, "VALUE"); self.emit(Op::End); }
            if kind == HatKind::Touching { test = self.here(); self.input(b, "TOUCHINGOBJECTMENU"); self.emit(Op::Touching); self.emit(Op::End); }
            let start = self.here();
            self.stack(b.get("next"));
            self.emit(Op::End);
            self.code.hats.push(Hat { kind, start, test });
        }
        self.code
    }

    fn here(&self) -> u32 { self.code.ops.len() as u32 }
    fn emit(&mut self, o: Op) -> usize { self.code.ops.push(o); self.code.ops.len() - 1 }
    fn constant(&mut self, s: &str) {
        let i = match self.consts.get(s) {
            Some(i) => *i,
            None => { let i = self.code.consts.len() as u32; self.code.consts.push(Value::text(s)); self.consts.insert(s.into(), i); i }
        };
        self.emit(Op::Const(i));
    }
    fn literal(&mut self, s: &str) {
        match canonical(s) {
            Some(n) if !self.names.contains(s) => { self.emit(Op::Num(n)); }
            _ => self.constant(s),
        }
    }

    fn var(&mut self, id: &str, name: &str) -> (bool, u32) {
        if !self.is_stage { if let Some(i) = self.local.ids.get(id) { return (false, *i); } }
        if let Some(i) = self.stage.ids.get(id) { return (true, *i); }
        if !self.is_stage { if let Some(i) = self.local.names.get(name) { return (false, *i); } }
        if let Some(i) = self.stage.names.get(name) { return (true, *i); }
        (true, self.stage.add_var(id, name, Value::Num(0.0)))
    }
    fn list(&mut self, id: &str, name: &str) -> u32 {
        if !self.is_stage { if let Some(i) = self.local.list_ids.get(id) { return *i; } }
        if let Some(i) = self.stage.list_ids.get(id) { return *i | STAGE_LIST; }
        if !self.is_stage { if let Some(i) = self.local.list_names.get(name) { return *i; } }
        if let Some(i) = self.stage.list_names.get(name) { return *i | STAGE_LIST; }
        self.stage.add_list(id, name, vec![]) | STAGE_LIST
    }
    fn field_var(&mut self, b: &Json, n: &str) -> (bool, u32) { let f = &b["fields"][n]; let (name, id) = (f[0].as_str().unwrap_or("").to_string(), f[1].as_str().unwrap_or("").to_string()); self.var(&id, &name) }
    fn field_list(&mut self, b: &Json) -> u32 { let f = &b["fields"]["LIST"]; let (name, id) = (f[0].as_str().unwrap_or("").to_string(), f[1].as_str().unwrap_or("").to_string()); self.list(&id, &name) }

    /// Leaves the value of an input on the stack.
    fn input(&mut self, b: &Json, n: &str) {
        let v = &b["inputs"][n][1];
        self.value(v);
    }
    fn value(&mut self, v: &Json) {
        match v {
            Json::String(id) => match self.blocks.get(id) { Some(b) => self.reporter(b), None => { self.emit(Op::Num(0.0)); } },
            Json::Array(a) if a.len() > 1 => {
                let kind = a[0].as_i64().unwrap_or(10);
                let t = match &a[1] { Json::String(s) => s.clone(), o => o.to_string() };
                match kind {
                    12 => { let (g, i) = self.var(a.get(2).and_then(|x| x.as_str()).unwrap_or(""), &t); self.emit(if g { Op::GetG(i) } else { Op::GetL(i) }); }
                    13 => { let i = self.list(a.get(2).and_then(|x| x.as_str()).unwrap_or(""), &t); self.emit(Op::LText(i)); }
                    11 | 9 => self.constant(&t),
                    _ => self.literal(&t),
                }
            }
            _ => { let e = self.code.consts.len() as u32; let _ = e; self.constant(""); }
        }
    }
    /// A name typed into the block itself stays a text ("1" is the costume with that name), everything else is a normal input.
    fn condition(&mut self, b: &Json, n: &str) { if b["inputs"][n][1].is_null() { self.emit(Op::Num(0.0)); } else { self.input(b, n); } }

    fn two(&mut self, b: &Json, x: &str, y: &str, o: Op) { self.input(b, x); self.input(b, y); self.emit(o); }

    fn reporter(&mut self, b: &Json) {
        let op = b["opcode"].as_str().unwrap_or("");
        let fields = &b["fields"];
        let fs = |n: &str| fields[n][0].as_str().unwrap_or("").to_string();
        match op {
            "operator_add" => self.two(b, "NUM1", "NUM2", Op::Add),
            "operator_subtract" => self.two(b, "NUM1", "NUM2", Op::Sub),
            "operator_multiply" => self.two(b, "NUM1", "NUM2", Op::Mul),
            "operator_divide" => self.two(b, "NUM1", "NUM2", Op::Div),
            "operator_mod" => self.two(b, "NUM1", "NUM2", Op::Mod),
            "operator_random" => self.two(b, "FROM", "TO", Op::Random),
            "operator_lt" => self.two(b, "OPERAND1", "OPERAND2", Op::Lt),
            "operator_gt" => self.two(b, "OPERAND1", "OPERAND2", Op::Gt),
            "operator_equals" => self.two(b, "OPERAND1", "OPERAND2", Op::Eq),
            "operator_and" | "operator_or" => {
                self.condition(b, "OPERAND1");
                let j = self.emit(Op::AndJ(0));
                self.condition(b, "OPERAND2"); self.emit(Op::ToBool);
                let h = self.here();
                self.code.ops[j] = if op == "operator_and" { Op::AndJ(h) } else { Op::OrJ(h) };
            }
            "operator_not" => { self.condition(b, "OPERAND"); self.emit(Op::Not); }
            "operator_join" => self.two(b, "STRING1", "STRING2", Op::Join),
            "operator_letter_of" => self.two(b, "LETTER", "STRING", Op::Letter),
            "operator_length" => { self.input(b, "STRING"); self.emit(Op::Len); }
            "operator_contains" => self.two(b, "STRING1", "STRING2", Op::Contains),
            "operator_round" => { self.input(b, "NUM"); self.emit(Op::Round); }
            "operator_mathop" => { self.input(b, "NUM"); let n = fs("OPERATOR").to_lowercase(); let i = MATH.iter().position(|m| *m == n).unwrap_or(99); self.emit(Op::Math(i as u8)); }
            "data_variable" => { let (g, i) = self.field_var(b, "VARIABLE"); self.emit(if g { Op::GetG(i) } else { Op::GetL(i) }); }
            "data_listcontents" => { let i = self.field_list(b); self.emit(Op::LText(i)); }
            "data_itemoflist" => { let i = self.field_list(b); self.input(b, "INDEX"); self.emit(Op::LItem(i)); }
            "data_itemnumoflist" => { let i = self.field_list(b); self.input(b, "ITEM"); self.emit(Op::LFind(i)); }
            "data_lengthoflist" => { let i = self.field_list(b); self.emit(Op::LLen(i)); }
            "data_listcontainsitem" => { let i = self.field_list(b); self.input(b, "ITEM"); self.emit(Op::LHas(i)); }
            "argument_reporter_string_number" | "argument_reporter_boolean" => {
                let n = fs("VALUE");
                match self.params.iter().rposition(|p| *p == n) {
                    Some(i) => { self.emit(Op::Param(i as u32)); }
                    None => { let l = n.to_lowercase(); self.emit(Op::Num(if l == "is turbowarp?" || l == "is compiled?" { 1.0 } else { 0.0 })); if l.starts_with("is ") { self.emit(Op::ToBool); } }
                }
            }
            "procedures_call" => { self.call(b, true); }
            "motion_xposition" => { self.emit(Op::X); }
            "motion_yposition" => { self.emit(Op::Y); }
            "motion_direction" => { self.emit(Op::Dir); }
            "looks_size" => { self.emit(Op::Size); }
            "looks_costumenumbername" => { self.emit(if fs("NUMBER_NAME") == "number" { Op::CostumeNum } else { Op::CostumeName }); }
            "looks_backdropnumbername" => { self.emit(if fs("NUMBER_NAME") == "number" { Op::BackdropNum } else { Op::BackdropName }); }
            "sound_volume" => { self.emit(Op::Volume); }
            "sensing_touchingobject" => { self.input(b, "TOUCHINGOBJECTMENU"); self.emit(Op::Touching); }
            "sensing_touchingcolor" => { self.input(b, "COLOR"); self.emit(Op::TouchColor); }
            "sensing_coloristouchingcolor" => self.two(b, "COLOR", "COLOR2", Op::ColorTouch),
            "sensing_distanceto" => { self.input(b, "DISTANCETOMENU"); self.emit(Op::Dist); }
            "sensing_mousex" => { self.emit(Op::MouseX); }
            "sensing_mousey" => { self.emit(Op::MouseY); }
            "sensing_mousedown" => { self.emit(Op::MouseDown); }
            "sensing_keypressed" => { self.input(b, "KEY_OPTION"); self.emit(Op::Key); }
            "sensing_answer" => { self.emit(Op::Answer); }
            "sensing_timer" => { self.emit(Op::Timer); }
            "sensing_loudness" => { self.emit(Op::Loud); }
            "sensing_loud" => { self.emit(Op::Loud); self.emit(Op::Num(10.0)); self.emit(Op::Gt); }
            "sensing_username" => { self.emit(Op::User); }
            "sensing_dayssince2000" => { self.emit(Op::Days); }
            "sensing_current" => { let n = fs("CURRENTMENU").to_lowercase(); let i = ["year", "month", "date", "dayofweek", "hour", "minute", "second"].iter().position(|x| *x == n).unwrap_or(9); self.emit(Op::Current(i as u8)); }
            "sensing_of" => { self.input(b, "OBJECT"); let n = fs("PROPERTY"); self.constant(&n); let Some(Op::Const(i)) = self.code.ops.pop() else { unreachable!() }; self.emit(Op::Of(i)); }
            "control_get_counter" => { self.emit(Op::Counter); }
            "music_getTempo" => { self.emit(Op::GetTempo); }
            "translate_getTranslate" => self.input(b, "WORDS"),
            "translate_getViewerLanguage" => self.constant("en"),
            _ => {
                // the little menus inside of blocks: their value is their only field
                let one = fields.as_object().filter(|m| m.len() == 1).and_then(|m| m.values().next()).and_then(|v| v[0].as_str().map(|s| s.to_string()));
                match one {
                    Some(t) if b["inputs"].as_object().map_or(true, |m| m.is_empty()) => self.constant(&t),
                    _ => { self.unknown.insert(op.into()); self.constant(""); }
                }
            }
        }
    }

    fn call(&mut self, b: &Json, value: bool) {
        let m = &b["mutation"];
        let Some(&p) = self.proc_ids.get(m["proccode"].as_str().unwrap_or("")) else {
            if value { self.constant(""); }
            return;
        };
        let (ids, defaults) = self.proc_args[p as usize].clone();
        for (i, id) in ids.iter().enumerate() {
            if b["inputs"][id].is_null() {
                match defaults.get(i).map(|s| s.as_str()) { Some("false") => { self.emit(Op::Num(0.0)); self.emit(Op::ToBool); } Some(d) => self.literal(d), None => self.constant("") }
            } else { self.input(b, id); }
        }
        self.emit(Op::Call(p, self.depth, value));
    }

    fn stack(&mut self, first: Option<&Json>) {
        let mut next = first.and_then(|n| n.as_str());
        while let Some(id) = next {
            let Some(b) = self.blocks.get(id) else { break };
            self.statement(b);
            next = b["next"].as_str();
        }
    }
    fn branch(&mut self, b: &Json, n: &str) { self.depth = self.depth.saturating_add(1); self.stack(Some(&b["inputs"][n][1])); self.depth -= 1; }
    fn patch(&mut self, at: usize) {
        let h = self.here();
        self.code.ops[at] = match self.code.ops[at] { Op::JmpFalse(_) => Op::JmpFalse(h), Op::Jmp(_) => Op::Jmp(h), Op::RepTest(_) => Op::RepTest(h), Op::ForTest(v, _) => Op::ForTest(v, h), o => o };
    }

    fn statement(&mut self, b: &Json) {
        let op = b["opcode"].as_str().unwrap_or("");
        let fields = &b["fields"];
        let fs = |n: &str| fields[n][0].as_str().unwrap_or("");
        let effect = |n: &str| EFFECTS.iter().position(|e| e.eq_ignore_ascii_case(n)).unwrap_or(99) as u8;
        macro_rules! one { ($i:expr, $o:expr) => {{ self.input(b, $i); self.emit($o); }}; }
        match op {
            // variables
            "data_setvariableto" => { let (g, i) = self.field_var(b, "VARIABLE"); one!("VALUE", if g { Op::SetG(i) } else { Op::SetL(i) }) }
            "data_changevariableby" => { let (g, i) = self.field_var(b, "VARIABLE"); one!("VALUE", if g { Op::ChangeG(i) } else { Op::ChangeL(i) }) }
            "data_showvariable" | "data_hidevariable" => { let (g, i) = self.field_var(b, "VARIABLE"); self.emit(Op::VarShow(i | if g { STAGE_LIST } else { 0 }, op == "data_showvariable")); }
            "data_showlist" | "data_hidelist" => { let i = self.field_list(b); self.emit(Op::ListShow(i, op == "data_showlist")); }
            "data_addtolist" => { let i = self.field_list(b); one!("ITEM", Op::LAdd(i)) }
            "data_deleteoflist" => { let i = self.field_list(b); one!("INDEX", Op::LDel(i)) }
            "data_deletealloflist" => { let i = self.field_list(b); self.emit(Op::LClear(i)); }
            "data_insertatlist" => { let i = self.field_list(b); self.two(b, "ITEM", "INDEX", Op::LInsert(i)); }
            "data_replaceitemoflist" => { let i = self.field_list(b); self.two(b, "INDEX", "ITEM", Op::LSet(i)); }
            // control
            "control_if" => { self.condition(b, "CONDITION"); let j = self.emit(Op::JmpFalse(0)); self.branch(b, "SUBSTACK"); self.patch(j); }
            "control_if_else" => {
                self.condition(b, "CONDITION"); let j = self.emit(Op::JmpFalse(0)); self.branch(b, "SUBSTACK");
                let e = self.emit(Op::Jmp(0)); self.patch(j); self.branch(b, "SUBSTACK2"); self.patch(e);
            }
            "control_all_at_once" => self.branch(b, "SUBSTACK"),
            "control_forever" => { let h = self.here(); self.branch(b, "SUBSTACK"); self.emit(Op::LoopEnd(h)); }
            "control_repeat" => { self.input(b, "TIMES"); self.emit(Op::RepInit); let h = self.here(); let j = self.emit(Op::RepTest(0)); self.branch(b, "SUBSTACK"); self.emit(Op::LoopEnd(h)); self.patch(j); }
            "control_repeat_until" => { let h = self.here(); self.condition(b, "CONDITION"); self.emit(Op::Not); let j = self.emit(Op::JmpFalse(0)); self.branch(b, "SUBSTACK"); self.emit(Op::LoopEnd(h)); self.patch(j); }
            "control_while" => { let h = self.here(); self.condition(b, "CONDITION"); let j = self.emit(Op::JmpFalse(0)); self.branch(b, "SUBSTACK"); self.emit(Op::LoopEnd(h)); self.patch(j); }
            "control_for_each" => {
                let (g, i) = self.field_var(b, "VARIABLE"); self.emit(Op::Num(0.0)); let h = self.here(); self.input(b, "VALUE");
                let j = self.emit(Op::ForTest(i | if g { STAGE_LIST } else { 0 }, 0)); self.branch(b, "SUBSTACK"); self.emit(Op::LoopEnd(h)); self.patch(j);
            }
            "control_wait" => { one!("DURATION", Op::Wait); self.emit(Op::WaitPoll); }
            "control_wait_until" => { let h = self.here(); self.condition(b, "CONDITION"); self.emit(Op::WaitUntil(h)); }
            "control_stop" => match fs("STOP_OPTION") { "all" => { self.emit(Op::StopAll); } "this script" => { self.emit(Op::StopThis); } _ => { self.emit(Op::StopOther); } },
            "control_create_clone_of" => one!("CLONE_OPTION", Op::Clone),
            "control_delete_this_clone" => { self.emit(Op::DeleteClone); }
            "control_incr_counter" => { self.emit(Op::CounterAdd); }
            "control_clear_counter" => { self.emit(Op::CounterClear); }
            "procedures_call" => self.call(b, false),
            "procedures_return" => one!("VALUE", Op::RetVal),
            "event_broadcast" => one!("BROADCAST_INPUT", Op::Bc),
            "event_broadcastandwait" => { one!("BROADCAST_INPUT", Op::BcWait); self.emit(Op::BcPoll); }
            // motion
            "motion_gotoxy" => self.two(b, "X", "Y", Op::GotoXY),
            "motion_setx" => one!("X", Op::SetX),
            "motion_sety" => one!("Y", Op::SetY),
            "motion_changexby" => one!("DX", Op::ChangeX),
            "motion_changeyby" => one!("DY", Op::ChangeY),
            "motion_movesteps" => one!("STEPS", Op::Move),
            "motion_turnright" => one!("DEGREES", Op::Turn(true)),
            "motion_turnleft" => one!("DEGREES", Op::Turn(false)),
            "motion_pointindirection" => one!("DIRECTION", Op::Point),
            "motion_pointtowards" => one!("TOWARDS", Op::PointTo),
            "motion_goto" => one!("TO", Op::GotoT),
            "motion_glidesecstoxy" => { self.input(b, "SECS"); self.two(b, "X", "Y", Op::Glide); self.emit(Op::GlidePoll); }
            "motion_glideto" => { self.two(b, "SECS", "TO", Op::GlideTo); self.emit(Op::GlidePoll); }
            "motion_ifonedgebounce" => { self.emit(Op::Bounce); }
            "motion_setrotationstyle" => { let i = match fs("STYLE") { "left-right" => 1, "don't rotate" => 2, _ => 0 }; self.emit(Op::RotStyle(i)); }
            // looks
            "looks_switchcostumeto" => one!("COSTUME", Op::Costume),
            "looks_nextcostume" => { self.emit(Op::NextCostume); }
            "looks_switchbackdropto" => one!("BACKDROP", Op::Backdrop),
            "looks_switchbackdroptoandwait" => { one!("BACKDROP", Op::BackdropWait); self.emit(Op::BcPoll); }
            "looks_nextbackdrop" => { self.emit(Op::NextBackdrop); }
            "looks_show" => { self.emit(Op::Show); }
            "looks_hide" => { self.emit(Op::Hide); }
            "looks_setsizeto" => one!("SIZE", Op::SetSize),
            "looks_changesizeby" => one!("CHANGE", Op::ChangeSize),
            "looks_seteffectto" => one!("VALUE", Op::SetFx(effect(fs("EFFECT")))),
            "looks_changeeffectby" => one!("CHANGE", Op::ChangeFx(effect(fs("EFFECT")))),
            "looks_cleargraphiceffects" => { self.emit(Op::ClearFx); }
            "looks_gotofrontback" => { self.emit(if fs("FRONT_BACK") == "front" { Op::Front } else { Op::Back }); }
            "looks_goforwardbackwardlayers" => one!("NUM", Op::Layer(fs("FORWARD_BACKWARD") == "forward")),
            "looks_say" => one!("MESSAGE", Op::Say(false)),
            "looks_think" => one!("MESSAGE", Op::Say(true)),
            "looks_sayforsecs" => self.two(b, "MESSAGE", "SECS", Op::SayFor(false)),
            "looks_thinkforsecs" => self.two(b, "MESSAGE", "SECS", Op::SayFor(true)),
            // sound
            "sound_play" => one!("SOUND_MENU", Op::Play),
            "sound_playuntildone" => one!("SOUND_MENU", Op::PlayWait),
            "sound_stopallsounds" => { self.emit(Op::StopSounds); }
            "sound_seteffectto" => one!("VALUE", Op::SndFx((fs("EFFECT").to_uppercase() == "PAN") as u8)),
            "sound_changeeffectby" => one!("VALUE", Op::SndFxBy((fs("EFFECT").to_uppercase() == "PAN") as u8)),
            "sound_cleareffects" => { self.emit(Op::SndClear); }
            "sound_setvolumeto" => one!("VOLUME", Op::Vol),
            "sound_changevolumeby" => one!("VOLUME", Op::VolBy),
            // sensing
            "sensing_askandwait" => one!("QUESTION", Op::Ask),
            "sensing_resettimer" => { self.emit(Op::ResetTimer); }
            "sensing_setdragmode" => { self.emit(Op::DragMode(fs("DRAG_MODE") == "draggable")); }
            // pen
            "pen_clear" => { self.emit(Op::PenClear); }
            "pen_stamp" => { self.emit(Op::Stamp); }
            "pen_penDown" => { self.emit(Op::PenDown); }
            "pen_penUp" => { self.emit(Op::PenUp); }
            "pen_setPenColorToColor" => one!("COLOR", Op::PenColor),
            "pen_setPenColorParamTo" => self.two(b, "COLOR_PARAM", "VALUE", Op::PenParam(false)),
            "pen_changePenColorParamBy" => self.two(b, "COLOR_PARAM", "VALUE", Op::PenParam(true)),
            "pen_setPenSizeTo" => one!("SIZE", Op::PenSize),
            "pen_changePenSizeBy" => one!("SIZE", Op::PenSizeBy),
            "pen_setPenShadeToNumber" => one!("SHADE", Op::PenShade(false)),
            "pen_changePenShadeBy" => one!("SHADE", Op::PenShade(true)),
            "pen_setPenHueToNumber" => one!("HUE", Op::PenHue(false)),
            "pen_changePenHueBy" => one!("HUE", Op::PenHue(true)),
            // music
            "music_playDrumForBeats" | "music_midiPlayDrumForBeats" => { self.two(b, "DRUM", "BEATS", Op::Drum); self.emit(Op::WaitPoll); }
            "music_restForBeats" => { one!("BEATS", Op::Rest); self.emit(Op::WaitPoll); }
            "music_playNoteForBeats" => { self.two(b, "NOTE", "BEATS", Op::Note); self.emit(Op::WaitPoll); }
            "music_setInstrument" | "music_midiSetInstrument" => one!("INSTRUMENT", Op::Instrument),
            "music_setTempo" => one!("TEMPO", Op::Tempo),
            "music_changeTempo" => one!("TEMPO", Op::TempoBy),
            "looks_hideallsprites" | "looks_changestretchby" | "looks_setstretchto" => {}
            _ => { self.unknown.insert(op.into()); }
        }
    }
}
