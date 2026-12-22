//! Draws the stage with OpenGL. The shader does the same maths as scratch-render.
use crate::skins::{fisheye, mosaic, Pixels, Pose, Skins};
use crate::vm::PenOp;
use glow::HasContext;
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use std::sync::mpsc::{channel, Receiver, Sender};

const VERT: &str = "
layout(location=0) in vec2 a;
uniform vec4 m; uniform vec2 o; uniform vec4 st; out vec2 uv;
void main(){ uv = vec2(0.5 - a.x, a.y + 0.5); vec2 p = vec2(m.x*a.x + m.z*a.y, m.y*a.x + m.w*a.y) + o; gl_Position = vec4(p * st.xy + st.zw, 0.0, 1.0); }";
const FRAG: &str = "
in vec2 uv; out vec4 c; uniform sampler2D tex; uniform float ghost;
void main(){ c = texture(tex, uv) * ghost; }";
const FRAG_FX: &str = "
in vec2 uv; out vec4 c; uniform sampler2D tex; uniform float ghost;
uniform float hue, fish, whirl, pix, mos, bright; uniform vec2 size;
const float e = 1e-3;
vec3 hsv(vec3 r){ vec4 k = vec4(0.0,-1.0/3.0,2.0/3.0,-1.0); vec4 a = r.b>r.g ? vec4(r.bg,k.wz) : vec4(r.gb,k.xy); vec4 b = r.r>a.x ? vec4(r.r,a.yzx) : vec4(a.xyw,r.r); float m=min(b.y,b.w); float C=b.x-m; return vec3(abs(b.z+(b.w-b.y)/(6.0*C+e)), C/(b.x+e), b.x); }
vec3 rgb(vec3 h){ vec3 r = clamp(vec3(abs(h.x*6.0-3.0)-1.0, 2.0-abs(h.x*6.0-2.0), 2.0-abs(h.x*6.0-4.0)),0.0,1.0); float C=h.z*h.y; return r*C+h.z-C; }
void main(){
 vec2 t = uv;
 if(mos>1.0) t = fract(mos*t);
 if(pix>0.0){ vec2 s=size/pix; t=(floor(t*s)+0.5)/s; }
 if(whirl!=0.0){ vec2 q=t-0.5; float f=max(1.0-length(q)/0.5,0.0); float w=whirl*f*f; float s=sin(w),k=cos(w); t=mat2(k,-s,s,k)*q+0.5; }
 if(fish!=1.0){ vec2 q=(t-0.5)/0.5; float l=length(q); float r=pow(min(l,1.0),fish)*max(1.0,l); t=0.5+r*(q/max(l,1e-6))*0.5; }
 c = texture(tex, t);
 if(hue!=0.0||bright!=0.0){
  c.rgb = clamp(c.rgb/(c.a+e),0.0,1.0);
  if(hue!=0.0){ vec3 h=hsv(c.rgb); if(h.z<0.055) h=vec3(0.0,1.0,0.055); else if(h.y<0.09) h=vec3(0.0,0.09,h.z); h.x=mod(h.x+hue,1.0); if(h.x<0.0) h.x+=1.0; c.rgb=rgb(h); }
  c.rgb = clamp(c.rgb+vec3(bright),0.0,1.0)*(c.a+e);
 }
 c *= ghost;
}";
const LINE_VERT: &str = "
layout(location=0) in vec2 a; uniform vec2 stage; uniform float thick; uniform float len; uniform vec4 pts; out vec2 uv;
void main(){ vec2 q=a+0.5; vec2 p=q; float r=thick*0.5+1.4142135623730951; uv.x=mix(0.0,len+r*2.0,q.x)-r; uv.y=((q.y-0.5)*r)+0.5; p.x*=len+2.0*r; p.y*=2.0*r; p-=r;
 vec2 d=pts.zw; d.x=(abs(d.x)<1e-3&&abs(d.y)<1e-3)?1e-3:d.x; vec2 n=d/max(len,1e-3); p=mat2(n.x,n.y,-n.y,n.x)*p; p+=pts.xy; gl_Position=vec4(p*2.0/stage,0.0,1.0); }";
const LINE_FRAG: &str = "
in vec2 uv; out vec4 c; uniform vec4 color; uniform float thick; uniform float len;
void main(){ float d=((uv.x-clamp(uv.x,0.0,len))*0.5)+0.5; float l=distance(vec2(0.5),vec2(d,uv.y))*2.0; l-=((thick-1.0)*0.5); c=color*clamp(1.0-l,0.0,1.0); }";

struct Mip { scale: f64, tex: glow::Texture, bytes: usize, used: u64 }
struct Prog { p: glow::Program, u: FxHashMap<&'static str, glow::UniformLocation> }

/// One thing to draw. Overlays (bubbles, monitors, the question) bring their own picture.
pub enum Item<'a> { Skin { skin: usize, pose: Pose }, Picture { key: &'a str, x: f64, y: f64, w: f64, h: f64 } }

pub struct Render {
    pub gl: glow::Context,
    plain: Prog, fx: Prog, line: Prog,
    vao: glow::VertexArray,
    mips: FxHashMap<usize, Vec<Mip>>,
    pictures: FxHashMap<String, (glow::Texture, u64)>,
    pen: Option<(glow::Framebuffer, glow::Texture, i32, i32)>,
    pub stage: (f64, f64),
    frame: u64,
    last_ratio: f64,
    bytes: usize,
    max_tex: f64,
    pub pen_scale: f64,
    pub budget: usize,
    /// false: every picture is made in its best size before it is shown (tests)
    pub background: bool,
    pool: rayon::ThreadPool,
    done: (Sender<Made>, Receiver<Made>),
    asked: FxHashMap<usize, f64>,
}
type Made = (usize, f64, Pixels);

impl Render {
    pub fn new(gl: glow::Context, stage: (f64, f64), es: bool) -> Result<Render, String> { unsafe {
        let head = if es { "#version 300 es\nprecision highp float;\n" } else { "#version 330 core\n" };
        let prog = |v: &str, f: &str, names: &[&'static str]| -> Result<Prog, String> {
            let p = gl.create_program()?;
            for (k, s) in [(glow::VERTEX_SHADER, v), (glow::FRAGMENT_SHADER, f)] {
                let h = gl.create_shader(k)?;
                gl.shader_source(h, &format!("{head}{s}"));
                gl.compile_shader(h);
                if !gl.get_shader_compile_status(h) { return Err(gl.get_shader_info_log(h)); }
                gl.attach_shader(p, h);
            }
            gl.link_program(p);
            if !gl.get_program_link_status(p) { return Err(gl.get_program_info_log(p)); }
            let u = names.iter().filter_map(|n| gl.get_uniform_location(p, n).map(|l| (*n, l))).collect();
            Ok(Prog { p, u })
        };
        let plain = prog(VERT, FRAG, &["m", "o", "st", "ghost"])?;
        let fx = prog(VERT, FRAG_FX, &["m", "o", "st", "ghost", "hue", "fish", "whirl", "pix", "mos", "bright", "size"])?;
        let line = prog(LINE_VERT, LINE_FRAG, &["stage", "thick", "len", "pts", "color"])?;
        let vao = gl.create_vertex_array()?;
        gl.bind_vertex_array(Some(vao));
        let vb = gl.create_buffer()?;
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(vb));
        let q: [f32; 8] = [-0.5, -0.5, 0.5, -0.5, -0.5, 0.5, 0.5, 0.5];
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, std::slice::from_raw_parts(q.as_ptr() as *const u8, 32), glow::STATIC_DRAW);
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 0, 0);
        gl.enable(glow::BLEND);
        gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
        gl.disable(glow::DEPTH_TEST);
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        let max_tex = (gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE) as f64).min(4096.0);
        Ok(Render { gl, plain, fx, line, vao, mips: FxHashMap::default(), pictures: FxHashMap::default(), pen: None, stage, frame: 1, last_ratio: 1.0, bytes: 0, max_tex, pen_scale: 1.0, budget: 700 << 20, background: true, done: channel(), asked: FxHashMap::default(),
            pool: rayon::ThreadPoolBuilder::new().num_threads(std::thread::available_parallelism().map_or(2, |n| n.get().saturating_sub(2).clamp(1, 6))).build().map_err(|e| e.to_string())? })
    } }

    fn upload(&self, p: &Pixels, nearest: bool) -> glow::Texture { unsafe {
        let gl = &self.gl;
        let t = gl.create_texture().unwrap();
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
        let f = if nearest { glow::NEAREST } else { glow::LINEAR } as i32;
        for (k, v) in [(glow::TEXTURE_MIN_FILTER, f), (glow::TEXTURE_MAG_FILTER, f), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32)] { gl.tex_parameter_i32(glow::TEXTURE_2D, k, v); }
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, p.w as i32, p.h as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&p.data)));
        t
    } }

    /// Which size of the picture fits? Returns the scale to make, when none is good enough.
    fn wanted(&self, skins: &Skins, skin: usize, need: f64) -> Option<f64> {
        let s = &skins.list[skin];
        let (w, h) = s.size();
        if w <= 0.0 || h <= 0.0 { return None; }
        let have = self.mips.get(&skin);
        if !s.costume.svg { return if have.map_or(true, |m| m.is_empty()) { Some(1.0) } else { None }; }
        let most = self.max_tex / w.max(h);
        let need = need.min(most).max(0.05);
        if have.map_or(false, |m| m.iter().any(|m| m.scale >= need * 0.8 && m.scale <= need * 3.0)) { return None; }
        // steps of a quarter octave, with a little extra so that small zooms do not need a new picture
        let step = 2f64.powf(((need * 1.1).log2() * 2.0).ceil() / 2.0);
        Some(step.min(most))
    }
    /// Makes all missing pictures at the same time on all processor cores. A picture that only is too small is improved in the background.
    pub fn prepare(&mut self, skins: &Skins, items: &[Item], ratio: f64) {
        let mut todo: FxHashMap<usize, f64> = FxHashMap::default();
        let mut later: Vec<(usize, f64)> = vec![];
        for i in items { if let Item::Skin { skin, pose } = i { if let Some(s) = self.wanted(skins, *skin, pose.sx.abs().max(pose.sy.abs()) / 100.0 * ratio) {
            if self.background && self.mips.get(skin).map_or(false, |m| !m.is_empty()) { later.push((*skin, s)); } else { let e = todo.entry(*skin).or_insert(s); *e = e.max(s); }
        } } }
        for (s, k) in later { self.ask(skins, s, k); }
        if todo.is_empty() { return; }
        let l: Vec<(usize, f64)> = todo.into_iter().collect();
        let done: Vec<Made> = l.into_par_iter().map(|(s, k)| (s, k, skins.list[s].pixels(k))).collect();
        for m in done { self.keep(m); }
        self.tidy();
    }
    fn keep(&mut self, (s, scale, p): Made) {
        let tex = self.upload(&p, false);
        let bytes = p.data.len();
        self.bytes += bytes;
        self.mips.entry(s).or_default().push(Mip { scale, tex, bytes, used: self.frame });
    }
    fn ask(&mut self, skins: &Skins, s: usize, k: f64) {
        if self.asked.get(&s).map_or(false, |a| *a >= k) { return; }
        self.asked.insert(s, k);
        let (skin, out) = (skins.list[s].clone(), self.done.0.clone());
        self.pool.spawn(move || { let _ = out.send((s, k, skin.pixels(k))); });
    }
    /// The other costumes of a sprite on the screen will probably be needed soon, so they are drawn in advance.
    pub fn soon(&mut self, skins: &Skins, list: &[usize], size: f64) {
        if !self.background || self.bytes > self.budget / 2 || self.asked.len() > 400 { return; }
        let ratio = self.last_ratio;
        for s in list { if !self.mips.contains_key(s) { if let Some(k) = self.wanted(skins, *s, size / 100.0 * ratio) { self.ask(skins, *s, k); } } }
    }
    /// Takes finished pictures from the background, a few in every frame.
    fn collect(&mut self) {
        let t = std::time::Instant::now();
        while t.elapsed().as_micros() < 1500 {
            let Ok(m) = self.done.1.try_recv() else { break };
            self.asked.remove(&m.0);
            self.keep(m);
        }
        self.tidy();
    }
    /// Forgets pictures that were not used for a while, when they need too much memory.
    fn tidy(&mut self) {
        if self.bytes < self.budget { return; }
        let mut l: Vec<(u64, usize, usize, usize)> = vec![];
        for (s, m) in &self.mips { for (i, x) in m.iter().enumerate() { if x.used + 120 < self.frame { l.push((x.used, *s, i, x.bytes)); } } }
        l.sort();
        let mut kill: Vec<(usize, usize)> = vec![];
        let mut b = self.bytes;
        for (_, s, i, n) in l { if b < self.budget * 3 / 4 { break; } b -= n; kill.push((s, i)); }
        kill.sort_by(|a, b| b.cmp(a));
        for (s, i) in kill { let m = self.mips.get_mut(&s).unwrap().remove(i); unsafe { self.gl.delete_texture(m.tex); } }
        self.bytes = b;
    }
    fn mip(&mut self, skin: usize, need: f64) -> Option<glow::Texture> {
        let f = self.frame;
        let m = self.mips.get_mut(&skin)?;
        // the smallest one that is big enough, or the biggest
        let mut best: Option<usize> = None;
        for (i, x) in m.iter().enumerate() {
            best = match best { None => Some(i), Some(b) => { let (c, n) = (m[b].scale, x.scale); let ok = |v: f64| v >= need * 0.8; if (ok(n) && (!ok(c) || n < c)) || (!ok(c) && n > c) { Some(i) } else { Some(b) } } };
        }
        let b = &mut m[best?];
        b.used = f;
        Some(b.tex)
    }

    fn draw_skin(&mut self, skins: &Skins, skin: usize, pose: &Pose, ratio: f64, st: [f32; 4]) { unsafe {
        let Some(tex) = self.mip(skin, pose.sx.abs().max(pose.sy.abs()) / 100.0 * ratio) else { return };
        let gl = &self.gl;
        let m = skins.matrix(skin, pose);
        let f = &pose.fx;
        let ghost = 1.0 - f[6] as f32 / 100.0;
        if ghost <= 0.0 { return; }
        let special = f[..6].iter().any(|v| *v != 0.0);
        let p = if special { &self.fx } else { &self.plain };
        gl.use_program(Some(p.p));
        gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        if !skins.list[skin].costume.svg {
            let near = |v: f64| v.abs() > 99.0 && v.abs() < 101.0;
            let k = if near(pose.sx * ratio) && near(pose.sy * ratio) && pose.dir % 90.0 == 0.0 && f[1..5].iter().all(|v| *v == 0.0) { glow::NEAREST } else { glow::LINEAR } as i32;
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, k); gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, k);
        }
        gl.uniform_4_f32(p.u.get("m"), m[0] as f32, m[1] as f32, m[2] as f32, m[3] as f32);
        gl.uniform_2_f32(p.u.get("o"), m[4] as f32, m[5] as f32);
        gl.uniform_4_f32(p.u.get("st"), st[0], st[1], st[2], st[3]);
        gl.uniform_1_f32(p.u.get("ghost"), ghost);
        if special {
            let s = skins.size(skin);
            gl.uniform_1_f32(p.u.get("hue"), ((f[0] / 200.0) % 1.0) as f32);
            gl.uniform_1_f32(p.u.get("fish"), fisheye(f[1]) as f32);
            gl.uniform_1_f32(p.u.get("whirl"), -f[2].to_radians() as f32);
            gl.uniform_1_f32(p.u.get("pix"), (f[3].abs() / 10.0) as f32);
            gl.uniform_1_f32(p.u.get("mos"), mosaic(f[4]) as f32);
            gl.uniform_1_f32(p.u.get("bright"), (f[5] / 100.0) as f32);
            gl.uniform_2_f32(p.u.get("size"), s.0 as f32, s.1 as f32);
        }
        gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
    } }

    pub fn has_picture(&mut self, key: &str) -> bool { let f = self.frame; match self.pictures.get_mut(key) { Some(p) => { p.1 = f; true } None => false } }
    pub fn add_picture(&mut self, key: &str, p: &Pixels) { let t = self.upload(p, false); self.pictures.insert(key.into(), (t, self.frame)); }

    fn pen_buffer(&mut self) -> (glow::Framebuffer, i32, i32) { unsafe {
        let (w, h) = ((self.stage.0 * self.pen_scale).round() as i32, (self.stage.1 * self.pen_scale).round() as i32);
        if self.pen.is_none() {
            let gl = &self.gl;
            let near = self.pen_scale <= 1.0;
            let t = self.upload(&Pixels { w: w as u32, h: h as u32, data: vec![0; (w * h * 4) as usize] }, near);
            let f = gl.create_framebuffer().unwrap();
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(f));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(t), 0);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            self.pen = Some((f, t, w, h));
        }
        let p = self.pen.as_ref().unwrap();
        (p.0, p.2, p.3)
    } }
    pub fn pen(&mut self, skins: &Skins, ops: Vec<PenOp>) { unsafe {
        if ops.is_empty() { return; }
        let (fb, w, h) = self.pen_buffer();
        let k = self.pen_scale;
        let stamps: Vec<Item> = ops.iter().filter_map(|o| if let PenOp::Stamp { skin, pose } = o { Some(Item::Skin { skin: *skin, pose: *pose }) } else { None }).collect();
        self.prepare(skins, &stamps, k);
        self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fb));
        self.gl.viewport(0, 0, w, h);
        self.gl.bind_vertex_array(Some(self.vao));
        for o in ops {
            match o {
                PenOp::Clear => { self.gl.clear_color(0.0, 0.0, 0.0, 0.0); self.gl.clear(glow::COLOR_BUFFER_BIT); }
                PenOp::Stamp { skin, pose } => { let st = [2.0 / self.stage.0 as f32, -2.0 / self.stage.1 as f32, 0.0, 0.0]; self.draw_skin(skins, skin, &pose, k, st); }
                PenOp::Line { color, size, from, to } => {
                    let gl = &self.gl;
                    let u = &self.line.u;
                    gl.use_program(Some(self.line.p));
                    let off = if size == 1.0 || size == 3.0 { 0.5 } else { 0.0 };
                    let (x, y, dx, dy) = ((from.0 + off) * k, (from.1 + off) * k, (to.0 - from.0) * k, (to.1 - from.1) * k);
                    gl.uniform_2_f32(u.get("stage"), w as f32, h as f32);
                    gl.uniform_1_f32(u.get("thick"), (size * k) as f32);
                    gl.uniform_1_f32(u.get("len"), dx.hypot(dy) as f32);
                    gl.uniform_4_f32(u.get("pts"), x as f32, -y as f32, dx as f32, -dy as f32);
                    let a = color[3];
                    gl.uniform_4_f32(u.get("color"), color[0] * a, color[1] * a, color[2] * a, a);
                    gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
                }
            }
        }
        self.gl.bind_framebuffer(glow::FRAMEBUFFER, None);
    } }

    /// Draws one frame into a window of this size. The stage keeps its shape, the rest stays black.
    pub fn draw(&mut self, skins: &Skins, items: &[Item], win: (i32, i32)) { unsafe {
        self.frame += 1;
        let (x, y, w, h) = fit(self.stage, win);
        let ratio = h as f64 / self.stage.1;
        self.last_ratio = ratio;
        self.collect();
        self.prepare(skins, items, ratio);
        let gl = &self.gl;
        gl.disable(glow::SCISSOR_TEST);
        gl.clear_color(0.0, 0.0, 0.0, 1.0);
        gl.clear(glow::COLOR_BUFFER_BIT);
        gl.viewport(x, y, w, h);
        gl.enable(glow::SCISSOR_TEST);
        gl.scissor(x, y, w, h);
        gl.clear_color(1.0, 1.0, 1.0, 1.0);
        gl.clear(glow::COLOR_BUFFER_BIT);
        gl.bind_vertex_array(Some(self.vao));
        gl.active_texture(glow::TEXTURE0);
        let st = [2.0 / self.stage.0 as f32, 2.0 / self.stage.1 as f32, 0.0, 0.0];
        for (n, i) in items.iter().enumerate() {
            match i {
                Item::Skin { skin, pose } => self.draw_skin(skins, *skin, pose, ratio, st),
                Item::Picture { key, x, y, w, h } => if let Some((t, _)) = self.pictures.get(*key) { self.quad(*t, *x, *y, *w, *h, st) },
            }
            if n == 0 { if let Some(p) = &self.pen { self.quad(p.1, 0.0, 0.0, self.stage.0, self.stage.1, st); } }
        }
        self.gl.disable(glow::SCISSOR_TEST);
        if self.frame % 600 == 0 { let f = self.frame; let gl = &self.gl; self.pictures.retain(|_, p| { let keep = p.1 + 600 > f; if !keep { gl.delete_texture(p.0); } keep }); }
    } }
    /// a picture with its middle at x, y
    fn quad(&self, t: glow::Texture, x: f64, y: f64, w: f64, h: f64, st: [f32; 4]) { unsafe {
        let gl = &self.gl;
        let p = &self.plain;
        gl.use_program(Some(p.p));
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
        gl.uniform_4_f32(p.u.get("m"), -w as f32, 0.0, 0.0, -h as f32);
        gl.uniform_2_f32(p.u.get("o"), x as f32, y as f32);
        gl.uniform_4_f32(p.u.get("st"), st[0], st[1], st[2], st[3]);
        gl.uniform_1_f32(p.u.get("ghost"), 1.0);
        gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
    } }
    pub fn screenshot(&self, w: i32, h: i32) -> Vec<u8> { unsafe {
        let mut b = vec![0u8; (w * h * 4) as usize];
        self.gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
        self.gl.read_pixels(0, 0, w, h, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut b)));
        let r = (w * 4) as usize;
        (0..h as usize).rev().flat_map(|y| b[y * r..(y + 1) * r].to_vec()).collect()
    } }
    pub fn memory(&self) -> usize { self.bytes }
}

/// The biggest place for the stage inside the window
pub fn fit(stage: (f64, f64), win: (i32, i32)) -> (i32, i32, i32, i32) {
    let k = (win.0 as f64 / stage.0).min(win.1 as f64 / stage.1);
    let (w, h) = ((stage.0 * k).round() as i32, (stage.1 * k).round() as i32);
    ((win.0 - w) / 2, (win.1 - h) / 2, w.max(1), h.max(1))
}
