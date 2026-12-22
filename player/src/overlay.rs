//! Speech bubbles, variables on the stage and the question box. They are written as SVG text and drawn like costumes.
use crate::render::{Item, Render};
use crate::skins::{draw_tree, fonts, parse_svg, Pixels};
use crate::value::Value;
use crate::vm::{MonitorKind, Vm};
use resvg::usvg::fontdb;

fn esc(s: &str) -> String {
    s.chars().filter(|c| *c >= ' ').map(|c| match c { '&' => "&amp;".into(), '<' => "&lt;".into(), '>' => "&gt;".into(), '"' => "&quot;".into(), c => c.to_string() }).collect()
}
/// Width of a text in the font of the interface
pub fn width(t: &str, size: f64) -> f64 {
    let db = fonts();
    let q = fontdb::Query { families: &[fontdb::Family::Name("Noto Sans")], weight: fontdb::Weight::MEDIUM, ..Default::default() };
    let Some(id) = db.query(&q).or(db.faces().next().map(|f| f.id)) else { return t.len() as f64 * size * 0.55 };
    db.with_face_data(id, |d, i| {
        let Ok(f) = ttf_parser::Face::parse(d, i) else { return t.len() as f64 * size * 0.55 };
        let k = size / f.units_per_em() as f64;
        t.chars().map(|c| f.glyph_index(c).and_then(|g| f.glyph_hor_advance(g)).map_or(size * 0.9, |a| a as f64 * k)).sum()
    }).unwrap_or(0.0)
}
fn wrap(t: &str, size: f64, max: f64) -> Vec<String> {
    let mut out = vec![];
    for line in t.split('\n') {
        let mut cur = String::new();
        for w in line.split_inclusive(' ') {
            if !cur.is_empty() && width(&(cur.clone() + w.trim_end()), size) > max { out.push(cur.trim_end().into()); cur = String::new(); }
            if width(w.trim_end(), size) > max { for c in w.chars() { if width(&format!("{cur}{c}"), size) > max { out.push(std::mem::take(&mut cur)); } cur.push(c); } } else { cur += w; }
        }
        out.push(cur.trim_end().into());
    }
    out
}
fn text(x: f64, y: f64, size: f64, color: &str, anchor: &str, bold: bool, t: &str) -> String {
    let b = if bold { format!(" stroke=\"{color}\" stroke-width=\".35\"") } else { String::new() };
    format!("<text x=\"{x:.2}\" y=\"{y:.2}\" font-family=\"Noto Sans\" font-weight=\"500\" font-size=\"{size}\" fill=\"{color}\" text-anchor=\"{anchor}\" xml:space=\"preserve\"{b}>{}</text>", esc(t))
}
fn picture(w: f64, h: f64, body: &str, scale: f64) -> Pixels {
    let s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">{body}</svg>");
    match parse_svg(&s) { Some(t) => draw_tree(&t, (w * scale).ceil() as u32, (h * scale).ceil() as u32), None => Pixels { w: 1, h: 1, data: vec![0; 4] } }
}

pub struct Placed { key: String, x: f64, y: f64, w: f64, h: f64 }
impl Placed { pub fn item(&self) -> Item<'_> { Item::Picture { key: &self.key, x: self.x, y: self.y, w: self.w, h: self.h } } }

/// Everything above the sprites. typed is the text in the answer box.
pub fn overlay(vm: &mut Vm, r: &mut Render, ratio: f64, typed: &str) -> Vec<Placed> {
    let mut out = vec![];
    let (sw, sh) = (vm.set.width / 2.0, vm.set.height / 2.0);
    let zoom = (ratio * 4.0).round() / 4.0;
    let mut put = |r: &mut Render, key: String, x: f64, y: f64, w: f64, h: f64, make: &dyn Fn() -> String| {
        if !r.has_picture(&key) { let p = picture(w, h, &make(), zoom.max(0.5)); r.add_picture(&key, &p); }
        out.push(Placed { key, x, y, w, h });
    };
    // bubbles, the newest one on top
    let mut speaking: Vec<usize> = vm.layers.iter().copied().filter(|i| vm.targets[*i].say.is_some()).collect();
    speaking.sort_by_key(|i| vm.targets[*i].say.as_ref().map_or(0, |s| s.order));
    for i in speaking {
        let t = &vm.targets[i];
        let Some(s) = &t.say else { continue };
        if !t.visible || s.text.is_empty() { continue; }
        let lines = wrap(&s.text, 14.0, 170.0);
        let tw = lines.iter().map(|l| width(l, 14.0)).fold(50.0, f64::max);
        let (bw, bh) = ((tw + 20.0).ceil(), lines.len() as f64 * 16.0 + 20.0);
        let (w, h) = (bw + 4.0, bh + 16.0);
        let (l, rt, _, top) = if i == 0 { (0.0, 0.0, 0.0, 0.0) } else { vm.skins.tight_bounds(vm.skin(i), &vm.pose(i)) };
        let mut right = s.right;
        if right && rt + w > sw && l - w > -sw { right = false; } else if !right && l - w < -sw && rt + w < sw { right = true; }
        let x = if right { (rt + w / 2.0).min(sw - w / 2.0) } else { (l - w / 2.0).max(-sw + w / 2.0) };
        let y = (top + h / 2.0).clamp(-sh + h / 2.0, sh - h / 2.0);
        let (think, key) = (s.think, format!("b{zoom}{}{}{}", s.think, right, s.text));
        put(r, key, x, y, w, h, &|| {
            let flip = if right { String::new() } else { format!(" transform=\"translate({w} 0) scale(-1 1)\"") };
            let tail = if think { format!("<circle cx=\"16\" cy=\"{}\" r=\"4\"/><circle cx=\"8\" cy=\"{}\" r=\"2.5\"/>", bh + 5.0, bh + 11.0) } else { String::new() };
            let edge = if think { format!("M18 2H{0}a16 16 0 0 1 16 16V{1}a16 16 0 0 1-16 16H18a16 16 0 0 1-16-16V18a16 16 0 0 1 16-16z", bw - 14.0, bh - 14.0) }
                else { format!("M18 2H{0}a16 16 0 0 1 16 16V{1}a16 16 0 0 1-16 16H34c-4 0-8 4-12 7-4 3-10 5-14 5-2 0-2-2-1-3 2-2 5-5 4-10-6-3-9-8-9-15V18a16 16 0 0 1 16-16z", bw - 14.0, bh - 14.0) };
            let mut b = format!("<g{flip} fill=\"#fff\" stroke=\"#000\" stroke-opacity=\".15\" stroke-width=\"4\"><path d=\"{edge}\"/>{tail}</g><g{flip} fill=\"#fff\"><path d=\"{edge}\"/>{tail}</g>");
            for (k, l) in lines.iter().enumerate() { b += &text(12.0, 24.0 + k as f64 * 16.0, 14.0, "#575E75", "start", false, l); }
            b
        });
    }
    // variables and lists
    for i in 0..vm.monitors.len() {
        if !vm.monitors[i].visible { continue; }
        let show = |v: &Value| match v { Value::Num(n) if n.fract() != 0.0 => { let s = format!("{n:.6}"); s.trim_end_matches('0').trim_end_matches('.').to_string() } v => v.string() };
        let v = vm.monitor_value(i);
        let m = &vm.monitors[i];
        let (px, py, color) = (m.x - sw, sh - m.y, m.color);
        if let MonitorKind::List(t, l) = m.kind {
            let list = &vm.targets[t].lists[l];
            let (w, h) = (if m.w > 0.0 { m.w } else { 100.0 }, if m.h > 0.0 { m.h } else { 200.0 });
            let rows = ((h - 44.0) / 22.0).floor().max(0.0) as usize;
            let from = m.scroll.min(list.len().saturating_sub(rows));
            let items: Vec<String> = list.iter().skip(from).take(rows).map(|v| { let mut s = show(v); while width(&s, 12.0) > w - 46.0 && !s.is_empty() { s.pop(); } s }).collect();
            let len = list.len();
            put(r, format!("l{zoom}{}{w}{h}{from}/{len}{}", m.label, items.join("\n")), px + w / 2.0, py - h / 2.0, w, h, &|| {
                let mut b = format!("<rect x=\".5\" y=\".5\" width=\"{}\" height=\"{}\" rx=\"4\" fill=\"#E6F0FF\" stroke=\"#C4CCD8\"/><path d=\"M.5 22V4.5a4 4 0 0 1 4-4H{}a4 4 0 0 1 4 4V22zM.5 {}v3.5a4 4 0 0 0 4 4H{}a4 4 0 0 0 4-4V{}z\" fill=\"#fff\"/>", w - 1.0, h - 1.0, w - 4.5, h - 20.0, w - 4.5, h - 20.0);
                b += &text(w / 2.0, 15.5, 12.0, "#575E75", "middle", true, &m.label);
                b += &text(w / 2.0, h - 6.0, 12.0, "#575E75", "middle", true, &format!("length {len}"));
                if len == 0 { b += &text(w / 2.0, h / 2.0 + 4.0, 12.0, "#575E75", "middle", false, "(empty)"); }
                for (k, s) in items.iter().enumerate() { let y = 24.0 + k as f64 * 22.0; b += &text(14.0, y + 14.5, 11.0, "#575E75", "middle", true, &(from + k + 1).to_string()); b += &format!("<rect x=\"28\" y=\"{y}\" width=\"{}\" height=\"20\" rx=\"3\" fill=\"{color}\"/>", w - 38.0); b += &text(33.0, y + 14.5, 12.0, "#fff", "start", false, s); }
                b
            });
            continue;
        }
        let s = show(&v);
        let large = m.mode == 1;
        let size = if large { 16.0 } else { 12.0 };
        let vw = (width(&s, size) + 10.0).max(40.0).ceil();
        let lw = if large { 0.0 } else { (width(&m.label, 12.0) + 11.0).ceil() };
        let h = if large { 24.0 } else if m.mode == 2 { 42.0 } else { 22.0 };
        let w = if large { vw } else { lw + vw + 12.0 };
        let knob = if m.mode == 2 { ((v.num() - m.min) / (m.max - m.min)).clamp(0.0, 1.0) } else { 0.0 };
        put(r, format!("m{zoom}{}{}{s}", m.mode, m.label), px + w / 2.0, py - h / 2.0, w, h, &|| {
            if large { return format!("<rect width=\"{w}\" height=\"{h}\" rx=\"4\" fill=\"{color}\"/>{}", text(w / 2.0, 17.5, 16.0, "#fff", "middle", false, &s)); }
            let mut b = format!("<rect x=\".5\" y=\".5\" width=\"{}\" height=\"{}\" rx=\"4\" fill=\"#E6F0FF\" stroke=\"#C4CCD8\"/>", w - 1.0, h - 1.0);
            b += &text(7.0, 15.5, 12.0, "#575E75", "start", true, &m.label);
            b += &format!("<rect x=\"{}\" y=\"3\" width=\"{vw}\" height=\"16\" rx=\"4\" fill=\"{color}\"/>", lw + 6.0);
            b += &text(lw + 6.0 + vw / 2.0, 15.5, 12.0, "#fff", "middle", false, &s);
            if m.mode == 2 { let x = 10.0 + knob * (w - 20.0); b += &format!("<rect x=\"8\" y=\"28\" width=\"{}\" height=\"5\" rx=\"2.5\" fill=\"#C4CCD8\"/><circle cx=\"{x}\" cy=\"30.5\" r=\"6.5\" fill=\"#855CD6\"/>", w - 16.0); }
            b
        });
    }
    // the question
    if let Some(q) = vm.questions.first() {
        let label = if q.spoken || q.text.is_empty() { String::new() } else { q.text.clone() };
        let w = vm.set.width - 16.0;
        let h = if label.is_empty() { 50.0 } else { 70.0 };
        put(r, format!("q{zoom}{label}\n{typed}"), 0.0, -sh + 8.0 + h / 2.0, w, h, &|| {
            let mut b = format!("<rect x=\"1\" y=\"1\" width=\"{}\" height=\"{}\" rx=\"8\" fill=\"#fff\" stroke=\"#C4CCD8\" stroke-width=\"2\"/>", w - 2.0, h - 2.0);
            if !label.is_empty() { b += &text(14.0, 20.0, 12.0, "#575E75", "start", true, &label); }
            let y = h - 41.0;
            b += &format!("<rect x=\"10\" y=\"{y}\" width=\"{}\" height=\"32\" rx=\"16\" fill=\"#fff\" stroke=\"#855CD6\" stroke-width=\"1.5\"/><circle cx=\"{}\" cy=\"{}\" r=\"12\" fill=\"#855CD6\"/><path d=\"M{} {}l4 4 7-8\" fill=\"none\" stroke=\"#fff\" stroke-width=\"2.5\" stroke-linecap=\"round\"/>", w - 20.0, w - 27.0, y + 16.0, w - 32.5, y + 16.5);
            let mut t = typed.to_string();
            while width(&t, 14.0) > w - 80.0 { t.remove(0); }
            b += &text(24.0, y + 21.0, 14.0, "#575E75", "start", false, &(t + "|"));
            b
        });
    }
    out
}
/// The monitor with a slider below the mouse, and the value it should get.
pub fn slider(vm: &Vm, x: f64, y: f64) -> Option<(usize, usize, f64)> {
    let (sw, sh) = (vm.set.width / 2.0, vm.set.height / 2.0);
    for m in vm.monitors.iter().rev().filter(|m| m.visible && m.mode == 2) {
        let MonitorKind::Var(t, v) = m.kind else { continue };
        let w = (width(&m.label, 12.0) + 11.0).ceil() + 52.0;
        let (px, py) = (x + sw - m.x, sh - y - m.y);
        if px >= 0.0 && px <= w && py >= 20.0 && py <= 42.0 {
            let k = ((px - 10.0) / (w - 20.0)).clamp(0.0, 1.0) * (m.max - m.min) + m.min;
            let whole = m.min.fract() == 0.0 && m.max.fract() == 0.0;
            return Some((t, v, if whole { k.round() } else { (k * 100.0).round() / 100.0 }));
        }
    }
    None
}
