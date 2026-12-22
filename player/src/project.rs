//! Reads a project: the folder made by the Executable Maker, or a plain .sb3. Songs, characters, stages and weeks are put together in things.rs.
use crate::value::{canonical, Value};
use serde_json::{Map, Value as Json};
use std::collections::HashMap;
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

#[derive(Clone)]
pub enum Source {
    File(PathBuf),
    Bytes(Arc<[u8]>),
    Missing(String),
    /// one frame of a sprite sheet: x, y, width, height, and is it lying on its side?
    Cut(Arc<Sheet>, [u32; 4], bool),
}

pub struct Sheet { pub file: PathBuf, image: OnceLock<Option<image::RgbaImage>> }
impl Sheet {
    pub fn new(file: PathBuf) -> Sheet { Sheet { file, image: OnceLock::new() } }
    fn get(&self) -> Option<&image::RgbaImage> { self.image.get_or_init(|| image::load_from_memory(&fs::read(&self.file).ok()?).ok().map(|i| i.into_rgba8())).as_ref() }
}

impl Source {
    pub fn image(&self) -> Option<image::RgbaImage> {
        match self {
            Source::Cut(s, [x, y, w, h], turned) => {
                let i = s.get()?;
                let c = image::imageops::crop_imm(i, *x, *y, *w, *h).to_image();
                Some(if *turned { image::imageops::rotate270(&c) } else { c })
            }
            o => image::load_from_memory(&o.read().ok()?).ok().map(|i| i.into_rgba8()),
        }
    }
    pub fn path(&self) -> Option<&Path> { match self { Source::File(p) => Some(p), _ => None } }
    pub fn read(&self) -> Result<Vec<u8>, String> {
        match self {
            Source::File(p) => fs::read(p).map_err(|e| format!("{}: {e}", p.display())),
            Source::Bytes(b) => Ok(b.to_vec()),
            Source::Missing(p) => Err(format!("{p} is missing")),
            Source::Cut(s, ..) => Err(format!("{} is a sprite sheet", s.file.display())),
        }
    }
}

pub struct Costume {
    pub name: String,
    pub data: Source,
    pub svg: bool,
    /// size in Scratch units
    pub size: (f64, f64),
    /// centre point in Scratch units, measured from the top left corner
    pub center: (f64, f64),
}

#[derive(Clone)]
pub struct Sound {
    pub name: String,
    pub data: Source,
}

#[derive(Default)]
pub struct Sprite {
    pub name: String,
    pub is_stage: bool,
    pub costumes: Vec<Arc<Costume>>,
    pub sounds: Vec<Sound>,
    pub vars: Vec<(String, String, Value)>,
    pub lists: Vec<(String, String, Vec<Value>)>,
    pub broadcasts: Vec<(String, String)>,
    pub blocks: Map<String, Json>,
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub direction: f64,
    pub visible: bool,
    pub draggable: bool,
    pub rotation: String,
    pub volume: f64,
    pub costume: usize,
    pub layer: f64,
    pub tempo: f64,
}

#[derive(Default)]
pub struct Project {
    pub sprites: Vec<Sprite>,
    pub monitors: Vec<Json>,
    pub notes: Vec<String>,
}

pub fn json_value(j: &Json) -> Value {
    match j {
        Json::Number(n) => Value::Num(n.as_f64().unwrap_or(0.0)),
        Json::Bool(b) => Value::Bool(*b),
        Json::String(s) => line_value(s),
        Json::Null => Value::text("null"),
        o => Value::text(o.to_string()),
    }
}

pub fn line_value(s: &str) -> Value {
    match canonical(s) {
        Some(n) => Value::Num(n),
        None => Value::text(s),
    }
}

/// Finds files: first in the mods, then in assets.
pub struct Files {
    pub roots: Vec<PathBuf>,
}

/// Folders that belong to a mod. When they lie directly in "mods", that folder is a mod of its own (like in Psych Engine).
const PARTS: [&str; 22] = ["data", "songs", "images", "characters", "stages", "weeks", "scripts", "sounds", "music", "fonts", "videos", "shaders", "custom_events", "custom_notetypes", "events", "notetypes", "achievements", "shared", "states", "substates", "source", "language"];

impl Files {
    pub fn new(base: &Path) -> Files {
        let dir = base.join("mods");
        let mut names: Vec<String> = fs::read_dir(&dir).map(|d| d.flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
        names.sort_by_key(|n| n.to_lowercase());
        let loose = names.iter().any(|n| PARTS.contains(&n.as_str()));
        names.retain(|n| !PARTS.contains(&n.as_str()));
        // modsList.txt holds the order, and which mods are on: "My Mod|1"
        let file = dir.join("modsList.txt");
        let old = fs::read_to_string(&file).unwrap_or_default();
        let mut list: Vec<(String, bool)> = old.trim_start_matches('\u{feff}').lines().filter_map(|l| { let (n, on) = l.trim().rsplit_once('|').unwrap_or((l.trim(), "1")); names.iter().find(|x| x.eq_ignore_ascii_case(n)).map(|x| (x.clone(), on.trim() != "0")) }).collect();
        for n in &names { if !list.iter().any(|l| l.0 == *n) { list.push((n.clone(), !n.starts_with('-'))); } }
        let new: String = list.iter().map(|l| format!("{}|{}\r\n", l.0, l.1 as u8)).collect();
        if new.replace('\r', "") != old.replace('\r', "") && dir.is_dir() { let _ = fs::write(&file, new); }
        let mut roots: Vec<PathBuf> = list.into_iter().filter(|l| l.1).map(|l| dir.join(l.0)).collect();
        if loose { roots.push(dir); }
        roots.push(base.join("assets"));
        Files { roots }
    }
    /// The file, or the same name with another ending: Inst.ogg may replace Inst.mp3.
    pub fn find(&self, name: &str, endings: &[&str]) -> Option<PathBuf> { self.roots.iter().find_map(|r| look(r, name, endings)) }
    pub fn text(&self, name: &str) -> Option<String> { self.find(name, &[]).and_then(|p| read_text(&p).ok()) }
    pub fn json(&self, name: &str) -> Result<Json, String> { read_json(&self.find(name, &[]).ok_or(format!("{name} is missing"))?) }
}
pub fn read_text(p: &Path) -> Result<String, String> { fs::read(p).map(|b| String::from_utf8_lossy(&b).trim_start_matches('\u{feff}').to_string()).map_err(|e| format!("{}: {e}", p.display())) }
pub fn read_json(p: &Path) -> Result<Json, String> { serde_json::from_str(read_text(p)?.trim_end_matches(|c: char| c == '\0' || c.is_whitespace())).map_err(|e| format!("{} has a mistake: {e}", p.display())) }
/// Big and small letters do not matter, also not on Linux.
pub fn look(root: &Path, name: &str, endings: &[&str]) -> Option<PathBuf> {
    let p = root.join(name);
    if p.is_file() { return Some(p); }
    let dir = same_dir(root, p.parent()?.strip_prefix(root).ok()?)?;
    let n = p.file_name()?.to_string_lossy().to_lowercase();
    let stem = n.rsplit_once('.').map(|x| x.0.to_string());
    let mut best: Option<(usize, PathBuf)> = None;
    if endings.is_empty() && cfg!(windows) { return None; }
    for e in fs::read_dir(dir).ok()?.flatten() {
        let m = e.file_name().to_string_lossy().to_lowercase();
        let k = if m == n { 0 } else if let (Some(s), Some((a, b))) = (&stem, m.rsplit_once('.')) { if a == s { match endings.iter().position(|x| *x == b) { Some(i) => i + 1, None => continue } } else { continue } } else { continue };
        if best.as_ref().map_or(true, |b| k < b.0) { best = Some((k, e.path())); }
    }
    best.map(|b| b.1)
}
pub fn same_dir(root: &Path, inner: &Path) -> Option<PathBuf> {
    let p = root.join(inner);
    if p.is_dir() { return Some(p); }
    if cfg!(windows) { return None; }
    let mut at = root.to_path_buf();
    for c in inner.components() {
        let n = c.as_os_str().to_string_lossy().to_lowercase();
        at = fs::read_dir(&at).ok()?.flatten().find(|e| e.file_name().to_string_lossy().to_lowercase() == n && e.path().is_dir())?.path();
    }
    Some(at)
}

pub fn f(o: &Json, k: &str, d: f64) -> f64 { o.get(k).and_then(|v| v.as_f64().or(v.as_str().and_then(|s| s.parse().ok()))).unwrap_or(d) }
pub fn s<'a>(o: &'a Json, k: &str) -> &'a str { o.get(k).and_then(|v| v.as_str()).unwrap_or("") }

pub fn svg_box(text: &str) -> (f64, f64, f64, f64) {
    let from = text.find("<svg").or(text.find(":svg").map(|i| i - 1)).unwrap_or(0);
    let tag = &text[from..from + text[from..].find('>').unwrap_or(0)];
    let attr = |n: &str| -> Option<&str> {
        let mut at = 0;
        while let Some(i) = tag[at..].find(n) {
            let a = at + i;
            at = a + n.len();
            if a == 0 || !tag.as_bytes()[a - 1].is_ascii_whitespace() { continue; }
            let rest = tag[at..].trim_start();
            if let Some(r) = rest.strip_prefix('=') {
                let r = r.trim_start();
                let q = r.chars().next()?;
                return r[1..].split(q).next();
            }
        }
        None
    };
    let n = |t: &str| t.trim().trim_end_matches(|c: char| c.is_ascii_alphabetic() || c == '%').parse::<f64>().ok();
    if let Some(v) = attr("viewBox") {
        let p: Vec<f64> = v.split(|c: char| c == ',' || c.is_whitespace()).filter(|x| !x.is_empty()).filter_map(|x| x.parse().ok()).collect();
        if p.len() == 4 && p[2] > 0.0 && p[3] > 0.0 { return (p[0], p[1], p[2], p[3]); }
    }
    (0.0, 0.0, attr("width").and_then(n).unwrap_or(0.0), attr("height").and_then(n).unwrap_or(0.0))
}

pub fn bitmap_size(b: &[u8]) -> (f64, f64) {
    let r = image::ImageReader::new(Cursor::new(b)).with_guessed_format().ok().and_then(|r| r.into_dimensions().ok()).unwrap_or((0, 0));
    (r.0 as f64, r.1 as f64)
}

fn is_svg(b: &[u8]) -> bool {
    let head = &b[..b.len().min(2000)];
    let t = String::from_utf8_lossy(head);
    t.trim_start_matches('\u{feff}').trim_start().starts_with('<')
}

pub fn make_costume(name: &str, src: Source, center: (f64, f64), res: f64, declared: Option<(f64, f64)>) -> Costume {
    // With a known size only the ending counts, so that a big game starts fast.
    if let (Some(d), Some(p)) = (declared, src.path()) { if d.0 > 0.0 && d.1 > 0.0 { return Costume { name: name.into(), svg: p.extension().map_or(false, |e| e.eq_ignore_ascii_case("svg")), data: src, size: d, center }; } }
    let bytes = src.read().unwrap_or_default();
    let svg = is_svg(&bytes);
    let mut center = center;
    let size;
    if svg {
        let text = String::from_utf8_lossy(&bytes);
        let (x, y, w, h) = svg_box(&text);
        size = (w, h);
        if declared.is_none() { center = (center.0 - x, center.1 - y); }
    } else {
        let (w, h) = bitmap_size(&bytes);
        size = (w / res, h / res);
        if declared.is_none() { center = (center.0 / res, center.1 / res); }
    }
    // A replaced picture may have another size or type. It is fitted into the old one.
    let size = match declared { Some(d) if d.0 > 0.0 && d.1 > 0.0 => d, _ => size };
    Costume { name: name.into(), data: src, svg, size, center }
}

/// One sprite. `asset` turns the entry of a costume or sound into its data.
pub fn read_sprite(o: &Json, files: Option<&Files>, asset: &dyn Fn(&Json) -> Source, notes: &mut Vec<String>) -> Sprite {
    let mut sp = Sprite {
        name: s(o, "name").into(), is_stage: o.get("isStage").and_then(|v| v.as_bool()).unwrap_or(false),
        x: f(o, "x", 0.0), y: f(o, "y", 0.0), size: f(o, "size", 100.0), direction: f(o, "direction", 90.0),
        visible: o.get("visible").and_then(|v| v.as_bool()).unwrap_or(true), draggable: o.get("draggable").and_then(|v| v.as_bool()).unwrap_or(false),
        rotation: o.get("rotationStyle").and_then(|v| v.as_str()).unwrap_or("all around").into(), volume: f(o, "volume", 100.0), costume: f(o, "currentCostume", 0.0).max(0.0) as usize,
        layer: f(o, "layerOrder", 0.0), tempo: f(o, "tempo", 60.0), ..Default::default()
    };
    let list = |k: &str| o.get(k).and_then(|v| v.as_array()).cloned().unwrap_or_default();
    use rayon::prelude::*;
    let cs: Vec<(String, Source, (f64, f64), f64, Option<(f64, f64)>)> = list("costumes").iter().map(|c| {
        let size = c.get("size").and_then(|v| v.as_array()).map(|a| (a[0].as_f64().unwrap_or(0.0), a[1].as_f64().unwrap_or(0.0)));
        let center = match c.get("center").and_then(|v| v.as_array()) { Some(a) => (a[0].as_f64().unwrap_or(0.0), a[1].as_f64().unwrap_or(0.0)), None => (f(c, "rotationCenterX", 0.0), f(c, "rotationCenterY", 0.0)) };
        let mut res = f(c, "bitmapResolution", 1.0);
        if res <= 0.0 { res = 1.0; }
        (s(c, "name").to_string(), asset(c), center, res, size)
    }).collect();
    for c in &cs { if let Source::Missing(p) = &c.1 { notes.push(format!("{p} is missing (costume \"{}\" of {})", c.0, sp.name)); } }
    sp.costumes = cs.into_par_iter().map(|(n, src, c, r, z)| Arc::new(make_costume(&n, src, c, r, z))).collect();
    if sp.costumes.is_empty() {
        sp.costumes.push(Arc::new(Costume { name: "empty".into(), data: Source::Bytes(Arc::from(&b""[..])), svg: true, size: (0.0, 0.0), center: (0.0, 0.0) }));
    }
    for c in list("sounds") {
        let a = asset(&c);
        if let Source::Missing(p) = &a { notes.push(format!("{p} is missing (sound \"{}\" of {})", s(&c, "name"), sp.name)); }
        sp.sounds.push(Sound { name: s(&c, "name").into(), data: a });
    }
    if let Some(m) = o.get("variables").and_then(|v| v.as_object()) {
        for (id, v) in m { if let Some(a) = v.as_array() { if a.len() > 1 { sp.vars.push((id.clone(), a[0].as_str().unwrap_or("").into(), json_value(&a[1]))); } } }
    }
    if let Some(m) = o.get("lists").and_then(|v| v.as_object()) {
        for (id, v) in m {
            let Some(a) = v.as_array() else { continue };
            if a.len() < 2 { continue; }
            let items = match &a[1] {
                Json::Array(l) => l.iter().map(json_value).collect(),
                Json::Object(l) => {
                    let name = l.get("file").and_then(|x| x.as_str()).unwrap_or("");
                    match files.and_then(|fs| fs.find(name, &[])).and_then(|p| fs::read_to_string(p).ok()) {
                        Some(t) => {
                            let t = t.trim_start_matches('\u{feff}');
                            let mut l: Vec<Value> = t.split('\n').map(|x| line_value(x.strip_suffix('\r').unwrap_or(x))).collect();
                            if t.ends_with('\n') || t.is_empty() { l.pop(); }
                            l
                        }
                        None => { notes.push(format!("{name} is missing (list \"{}\" of {})", a[0].as_str().unwrap_or(""), sp.name)); vec![] }
                    }
                }
                _ => vec![],
            };
            sp.lists.push((id.clone(), a[0].as_str().unwrap_or("").into(), items));
        }
    }
    if let Some(m) = o.get("broadcasts").and_then(|v| v.as_object()) {
        for (id, v) in m { sp.broadcasts.push((id.clone(), v.as_str().unwrap_or("").into())); }
    }
    match o.get("blocks") {
        Some(Json::Object(m)) => sp.blocks = m.clone(),
        _ => if let (Some(c), Some(fs)) = (o.get("code").and_then(|c| c.as_str()), files) {
            match fs.json(c) { Ok(Json::Object(m)) => sp.blocks = m, Ok(_) => {}, Err(e) => notes.push(e) }
        }
    }
    sp
}

pub fn unzip(bytes: &[u8]) -> Result<HashMap<String, Arc<[u8]>>, String> {
    let mut z = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let mut m = HashMap::new();
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|e| e.to_string())?;
        if e.is_dir() { continue; }
        let mut v = Vec::with_capacity(e.size() as usize);
        e.read_to_end(&mut v).map_err(|e| e.to_string())?;
        let n = e.name().rsplit('/').next().unwrap_or("").to_string();
        m.insert(n, Arc::from(v));
    }
    Ok(m)
}

fn zip_asset(m: &HashMap<String, Arc<[u8]>>) -> impl Fn(&Json) -> Source + '_ {
    move |c| {
        let n = if s(c, "md5ext").is_empty() { format!("{}.{}", s(c, "assetId"), s(c, "dataFormat")) } else { s(c, "md5ext").to_string() };
        match m.get(&n) { Some(b) => Source::Bytes(b.clone()), None => Source::Missing(n) }
    }
}

/// A plain .sb3 file. Also returns the settings TurboWarp keeps in a comment.
pub fn load_sb3(path: &Path) -> Result<(Project, Option<Json>), String> {
    let m = unzip(&fs::read(path).map_err(|e| e.to_string())?)?;
    let j: Json = serde_json::from_slice(m.get("project.json").ok_or("There is no project.json in this file")?).map_err(|e| e.to_string())?;
    let mut p = Project::default();
    let mut cfg = None;
    for t in j.get("targets").and_then(|t| t.as_array()).ok_or("This is not a Scratch 3 project")? {
        p.sprites.push(read_sprite(t, None, &zip_asset(&m), &mut p.notes));
        if let Some(c) = t.get("comments").and_then(|c| c.as_object()) {
            for x in c.values() {
                for l in s(x, "text").lines() {
                    if let Some(i) = l.find("_twconfig_") { cfg = serde_json::from_str(l[..i].trim()).ok().or(cfg); }
                }
            }
        }
    }
    p.monitors = j.get("monitors").and_then(|t| t.as_array()).cloned().unwrap_or_default();
    Ok((p, cfg))
}

pub fn load_folder(base: &Path) -> Result<Project, String> {
    let files = Files::new(base);
    let main = files.json("project.json")?;
    let mut p = Project::default();
    crate::things::load(&files, &main, &mut p)?;
    p.monitors = main.get("monitors").and_then(|t| t.as_array()).cloned().unwrap_or_default();
    Ok(p)
}
pub const PICTURES: [&str; 6] = ["svg", "png", "jpg", "jpeg", "gif", "bmp"];
pub const MUSIC: [&str; 4] = ["ogg", "mp3", "wav", "flac"];
/// The file of a costume or sound entry
pub fn asset(files: &Files, c: &Json) -> Source {
    let n = s(c, "file");
    match files.find(n, if c.get("center").is_some() { &PICTURES } else { &MUSIC }) { Some(p) => Source::File(p), None => Source::Missing(n.into()) }
}
