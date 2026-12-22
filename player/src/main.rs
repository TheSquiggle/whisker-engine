#![cfg_attr(windows, windows_subsystem = "windows")]
//! The player: opens the folder made by the Executable Maker (or a plain .sb3) and runs it in a window.
//! No browser and no Electron inside: the blocks run in vm.rs and OpenGL draws the pictures.
mod audio;
mod compile;
mod overlay;
mod project;
mod render;
mod save;
mod skins;
mod test;
mod things;
mod value;
mod vm;

use glutin::context::{ContextApi, ContextAttributesBuilder, NotCurrentGlContext, PossiblyCurrentContext, Version};
use glutin::display::{GetGlDisplay, GlDisplay};
use glutin::surface::{GlSurface, Surface, SwapInterval, WindowSurface};
use glutin_winit::GlWindow;
use raw_window_handle::HasWindowHandle;
use render::{Item, Render};
use serde_json::Value as Json;
use std::collections::HashMap;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use vm::{Settings, Vm};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

/// config.json. Everything has a default, so a missing or broken file is no problem.
pub struct Config { json: Json }
impl Config {
    fn num(&self, k: &str, d: f64) -> f64 { self.json.get(k).and_then(|v| v.as_f64()).unwrap_or(d) }
    fn flag(&self, k: &str, d: bool) -> bool { self.json.get(k).and_then(|v| v.as_bool()).unwrap_or(d) }
    fn text(&self, k: &str, d: &str) -> String { self.json.get(k).and_then(|v| v.as_str()).unwrap_or(d).to_string() }
    fn list(&self, k: &str) -> Vec<String> { self.json.get(k).and_then(|v| v.as_array()).map(|l| l.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default() }
}

fn log(base: &Path, lines: &[String]) {
    if lines.is_empty() { return; }
    for l in lines { eprintln!("{l}"); }
    let _ = std::fs::write(base.join("log.txt"), lines.join("\r\n") + "\r\n");
}

fn show_error(text: &str) {
    eprintln!("{text}");
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR};
        let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        MessageBoxW(std::ptr::null_mut(), w(text).as_ptr(), w("The game could not start").as_ptr(), MB_ICONERROR);
    }
}

pub struct Game {
    vm: Vm,
    config: Config,
    window: Option<Window>,
    context: Option<PossiblyCurrentContext>,
    surface: Option<Surface<WindowSurface>>,
    pub render: Option<Render>,
    next: Instant,
    last_save: Instant,
    held: HashMap<PhysicalKey, String>,
    typed: String,
    mouse: (f64, f64),
    slide: bool,
    size: (i32, i32),
    every: Duration,
    save: save::Save,
    edits: Option<save::Edits>,
    script: Option<Vec<String>>,
    failed: Option<String>,
    warm: (usize, usize),
    /// --stats=true writes the speed of the last second
    stats: bool,
    meter: (Instant, u32, f64, f64, f64, f64, f64),
}

impl Game {
    pub fn keep(&mut self) { self.save.store(&self.vm); if let Some(e) = &mut self.edits { e.check(&self.vm); } }
    /// One picture of the stage, drawn into the window.
    pub fn draw(&mut self) {
        let Some(r) = self.render.as_mut() else { return };
        let vm = &mut self.vm;
        let ops = std::mem::take(&mut vm.pen_ops);
        r.pen(&vm.skins, ops);
        let ratio = render::fit(r.stage, self.size).3 as f64 / r.stage.1;
        let over = overlay::overlay(vm, r, ratio, &self.typed);
        let mut items: Vec<Item> = Vec::with_capacity(vm.layers.len() + over.len());
        for n in 0..vm.layers.len() {
            let i = vm.layers[n];
            if i != 0 && !vm.targets[i].visible { continue; }
            items.push(Item::Skin { skin: vm.skin(i), pose: vm.pose(i) });
        }
        items.extend(over.iter().map(|o| o.item()));
        r.draw(&vm.skins, &items, self.size);
        // draw the other costumes of one visible sprite in advance
        let n = vm.layers.len();
        for _ in 0..n.min(8) {
            self.warm.0 = (self.warm.0 + 1) % n;
            let i = vm.layers[self.warm.0];
            if vm.targets[i].visible { let (s, k) = (vm.targets[i].sprite, vm.targets[i].size); r.soon(&vm.skins, &vm.sprites[s].skins, k); }
        }
    }
    fn step(&mut self) {
        let t0 = Instant::now();
        self.vm.step();
        self.vm.audio.check();
        let t1 = Instant::now();
        let mut t2 = t1;
        if self.vm.redraw {
            self.vm.redraw = false;
            self.draw();
            t2 = Instant::now();
            if let (Some(s), Some(c)) = (&self.surface, &self.context) { let _ = s.swap_buffers(c); }
        }
        if self.stats {
            let ms = |a: Instant, b: Instant| (b - a).as_secs_f64() * 1000.0;
            let m = &mut self.meter;
            m.1 += 1; m.2 += ms(t0, t1); m.3 += ms(t1, t2); m.4 = m.4.max(ms(t0, t1)); m.5 = m.5.max(ms(t1, t2)); m.6 += ms(t2, Instant::now());
            if m.0.elapsed().as_secs_f64() >= 1.0 {
                let n = m.1 as f64;
                eprintln!("{} fps, blocks {:.2} ms (most {:.1}), pictures {:.2} ms (most {:.1}), screen {:.2} ms, {} clones, {} MB", m.1, m.2 / n, m.4, m.3 / n, m.5, m.6 / n, self.vm.clones, self.render.as_ref().map_or(0, |r| r.memory() >> 20));
                self.meter = (Instant::now(), 0, 0.0, 0.0, 0.0, 0.0, 0.0);
            }
        }
        if self.last_save.elapsed() > Duration::from_secs(3) { self.last_save = Instant::now(); self.keep(); }
    }
    fn stage_point(&self) -> (f64, f64, bool) {
        let st = (self.vm.set.width, self.vm.set.height);
        let (x, y, w, h) = render::fit(st, self.size);
        let (px, py) = ((self.mouse.0 - x as f64) / w as f64, (self.mouse.1 - y as f64) / h as f64);
        ((px - 0.5) * st.0, (0.5 - py) * st.1, (0.0..=1.0).contains(&px) && (0.0..=1.0).contains(&py))
    }
    fn fullscreen(&self) {
        let Some(w) = &self.window else { return };
        w.set_fullscreen(if w.fullscreen().is_some() { None } else { Some(Fullscreen::Borderless(None)) });
    }
    fn typing(&mut self, key: &Key, text: Option<&str>) {
        match key {
            Key::Named(NamedKey::Enter) => { let t = std::mem::take(&mut self.typed); self.vm.give_answer(&t); }
            Key::Named(NamedKey::Backspace) => { self.typed.pop(); }
            _ => if let Some(t) = text { self.typed.extend(t.chars().filter(|c| !c.is_control())); }
        }
        self.vm.redraw = true;
    }
    fn open(&mut self, el: &ActiveEventLoop) -> Result<(), String> {
        let c = &self.config;
        let (w, h) = (c.num("windowWidth", 1280.0), c.num("windowHeight", 720.0));
        let mut a = Window::default_attributes().with_title(c.text("title", "Game")).with_inner_size(winit::dpi::LogicalSize::new(w, h)).with_window_icon(icon());
        if c.flag("fullscreen", false) { a = a.with_fullscreen(Some(Fullscreen::Borderless(None))); }
        if self.script.is_some() { a = a.with_inner_size(winit::dpi::PhysicalSize::new(w, h)); }
        let vsync = c.flag("vsync", true) && self.script.is_none();
        let (win, cfg) = glutin_winit::DisplayBuilder::new().with_window_attributes(Some(a)).build(el, glutin::config::ConfigTemplateBuilder::new(), |mut l| { use glutin::config::GlConfig; let first = l.next().unwrap(); l.fold(first, |a, b| if b.num_samples() < a.num_samples() { b } else { a }) }).map_err(|e| e.to_string())?;
        let win = win.ok_or("no window")?;
        let raw = win.window_handle().map_err(|e| e.to_string())?.as_raw();
        let d = cfg.display();
        let (ctx, es) = unsafe {
            match d.create_context(&cfg, &ContextAttributesBuilder::new().with_context_api(ContextApi::OpenGl(Some(Version::new(3, 3)))).build(Some(raw))) {
                Ok(c) => (c, false),
                Err(_) => (d.create_context(&cfg, &ContextAttributesBuilder::new().with_context_api(ContextApi::Gles(Some(Version::new(3, 0)))).build(Some(raw))).map_err(|e| format!("This computer needs a graphics driver with OpenGL 3.3 ({e})"))?, true),
            }
        };
        let sa = win.build_surface_attributes(Default::default()).map_err(|e| e.to_string())?;
        let s = unsafe { d.create_window_surface(&cfg, &sa).map_err(|e| e.to_string())? };
        let ctx = ctx.make_current(&s).map_err(|e| e.to_string())?;
        let _ = s.set_swap_interval(&ctx, if vsync { SwapInterval::Wait(NonZeroU32::new(1).unwrap()) } else { SwapInterval::DontWait });
        let gl = unsafe { glow::Context::from_loader_function_cstr(|n| d.get_proc_address(n) as *const _) };
        let mut r = Render::new(gl, (self.vm.set.width, self.vm.set.height), es)?;
        let z = win.inner_size();
        self.size = (z.width as i32, z.height as i32);
        if self.config.flag("smoothPen", true) { r.pen_scale = (z.height as f64 / self.vm.set.height).clamp(1.0, 4.0); }
        r.background = self.script.is_none();
        self.render = Some(r);
        // "display" means: as many frames as the screen shows
        let hz = win.current_monitor().and_then(|m| m.refresh_rate_millihertz()).unwrap_or(60000) as f64 / 1000.0;
        // Windows sometimes answers 0 or 1, which means "normal"
        let hz = if hz < 24.0 { 60.0 } else { hz };
        if self.stats { eprintln!("the screen shows {hz} pictures per second"); }
        let fps = if self.vm.set.fps > 0.0 { self.vm.set.fps } else { hz };
        self.every = Duration::from_secs_f64(1.0 / fps.clamp(1.0, 1000.0));
        if !self.config.flag("showMouse", true) { win.set_cursor_visible(false); }
        self.window = Some(win);
        self.context = Some(ctx);
        self.surface = Some(s);
        Ok(())
    }
}

fn icon() -> Option<winit::window::Icon> {
    let b = std::fs::read(base().join("assets/images/icon.png")).ok()?;
    let i = image::load_from_memory(&b).ok()?.thumbnail(64, 64).into_rgba8();
    let (w, h) = i.dimensions();
    winit::window::Icon::from_rgba(i.into_raw(), w, h).ok()
}

/// The name of a key in Scratch
fn key_name(k: &Key) -> Option<String> {
    Some(match k {
        Key::Named(n) => match n {
            NamedKey::Space => "space", NamedKey::ArrowLeft => "left arrow", NamedKey::ArrowRight => "right arrow", NamedKey::ArrowUp => "up arrow", NamedKey::ArrowDown => "down arrow", NamedKey::Enter => "enter",
            NamedKey::Backspace => "backspace", NamedKey::Delete => "delete", NamedKey::Shift => "shift", NamedKey::CapsLock => "caps lock", NamedKey::ScrollLock => "scroll lock", NamedKey::Control => "control", NamedKey::Escape => "escape",
            NamedKey::Insert => "insert", NamedKey::Home => "home", NamedKey::End => "end", NamedKey::PageUp => "page up", NamedKey::PageDown => "page down", NamedKey::Tab => "tab", _ => return None,
        }.into(),
        Key::Character(c) => c.chars().next()?.to_uppercase().collect(),
        _ => return None,
    })
}

impl ApplicationHandler for Game {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() { return; }
        if let Err(e) = self.open(el) { self.failed = Some(e); el.exit(); return; }
        if let Some(s) = self.script.take() { test::run(self, &s); el.exit(); return; }
        self.vm.audio.prepare();
        self.vm.green_flag();
        self.next = Instant::now();
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        // With vsync the screen decides the exact moment, so a frame may come a little early.
        let early = self.every / 8;
        if now + early >= self.next {
            self.step();
            self.next += self.every;
            if self.next + self.every * 3 < Instant::now() { self.next = Instant::now() + self.every; }
        }
        el.set_control_flow(ControlFlow::WaitUntil(self.next.checked_sub(early).unwrap_or(self.next)));
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        match e {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(z) => {
                if let (Some(s), Some(c), Some(w), Some(h)) = (&self.surface, &self.context, NonZeroU32::new(z.width), NonZeroU32::new(z.height)) { s.resize(c, w, h); self.size = (z.width as i32, z.height as i32); self.vm.redraw = true; }
            }
            WindowEvent::RedrawRequested => self.vm.redraw = true,
            WindowEvent::Focused(false) => { for (_, k) in self.held.drain() { self.vm.key(&k, false); } self.vm.mouse_button(false, true); }
            WindowEvent::KeyboardInput { event, is_synthetic, .. } => {
                if event.state == ElementState::Released { if let Some(k) = self.held.remove(&event.physical_key) { if !self.held.values().any(|x| *x == k) { self.vm.key(&k, false); } } return; }
                if is_synthetic { return; }
                let alt = self.held.values().any(|k| k == "alt");
                match &event.logical_key {
                    Key::Named(NamedKey::Alt) => { self.held.insert(event.physical_key, "alt".into()); return; }
                    Key::Named(NamedKey::F11) => { if !event.repeat { self.fullscreen(); } return; }
                    Key::Named(NamedKey::Enter) if alt => { if !event.repeat { self.fullscreen(); } return; }
                    _ => {}
                }
                if !self.vm.questions.is_empty() { self.typing(&event.logical_key.clone(), event.text.as_ref().map(|t| t.as_str())); return; }
                if let Some(k) = key_name(&event.logical_key) { self.held.insert(event.physical_key, k.clone()); self.vm.key(&k, true); }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.mouse = (position.x, position.y);
                let (x, y, _) = self.stage_point();
                self.vm.mouse_move(x, y);
                if self.slide { self.slide_to(x, y); }
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left | MouseButton::Right, .. } => {
                let (x, y, inside) = self.stage_point();
                let down = state == ElementState::Pressed;
                if down && self.slide_to(x, y) { self.slide = true; return; }
                if !down { self.slide = false; }
                self.vm.mouse_button(down, inside);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let y = match delta { MouseScrollDelta::LineDelta(_, y) => y as f64, MouseScrollDelta::PixelDelta(p) => p.y / 40.0 };
                if y == 0.0 { return; }
                let (mx, my, _) = self.stage_point();
                let (sx, sy) = (mx + self.vm.set.width / 2.0, self.vm.set.height / 2.0 - my);
                let mut used = false;
                for m in self.vm.monitors.iter_mut().filter(|m| m.visible) { if let vm::MonitorKind::List(..) = m.kind { let (w, h) = (if m.w > 0.0 { m.w } else { 100.0 }, if m.h > 0.0 { m.h } else { 200.0 }); if sx >= m.x && sx <= m.x + w && sy >= m.y && sy <= m.y + h { m.scroll = (m.scroll as f64 - y * 2.0).max(0.0) as usize; used = true; } } }
                if used { self.vm.redraw = true; return; }
                // Scratch only has key hats for the mouse wheel
                self.vm.wheel(y > 0.0);
            }
            _ => {}
        }
    }
    fn exiting(&mut self, _: &ActiveEventLoop) { self.keep(); }
}
impl Game {
    fn slide_to(&mut self, x: f64, y: f64) -> bool {
        match overlay::slider(&self.vm, x, y) { Some((t, v, n)) => { self.vm.targets[t].vars[v] = value::Value::Num(n); self.vm.redraw = true; true } None => false }
    }
}

/// The folder of the game: next to the program, or the current folder.
pub fn base() -> PathBuf {
    static B: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    B.get_or_init(|| {
        let args: Vec<String> = std::env::args().skip(1).collect();
        if let Some(a) = args.iter().find(|a| !a.starts_with("--") && Path::new(a).is_dir()) { return a.into(); }
        let e = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())).unwrap_or_default();
        if e.join("assets").is_dir() || !Path::new("assets").is_dir() { e } else { ".".into() }
    }).clone()
}

fn start() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let base = base();
    let mut json: Json = std::fs::read_to_string(base.join("config.json")).ok().and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok()).unwrap_or(Json::Object(Default::default()));
    let script = args.iter().find_map(|a| a.strip_prefix("--test=")).map(|p| std::fs::read_to_string(p).unwrap_or_default().lines().map(String::from).collect::<Vec<_>>());
    for a in &args { if let Some((k, v)) = a.strip_prefix("--").and_then(|a| a.split_once('=')) { json[k] = serde_json::from_str(v).unwrap_or(Json::String(v.into())); } }
    let sb3 = args.iter().find(|a| !a.starts_with("--") && Path::new(a).is_file());
    let project = match sb3 {
        Some(f) => {
            let (p, cfg) = project::load_sb3(Path::new(f))?;
            if json.get("title").is_none() { json["title"] = Path::new(f).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default().into(); }
            if let Some(c) = cfg {
                for (a, b) in [("framerate", "fps"), ("width", "width"), ("height", "height"), ("interpolation", "smooth"), ("turbo", "turbo")] { if let Some(v) = c.get(a) { if json.get(b).is_none() { json[b] = v.clone(); } } }
                if let Some(o) = c.get("runtimeOptions") { if o.get("maxClones").is_some() && json.get("maxClones").is_none() { json["maxClones"] = Json::from(o["maxClones"].as_f64().unwrap_or(1e9)); } for (a, b) in [("fencing", "fencing"), ("miscLimits", "limits")] { if let Some(v) = o.get(a) { if json.get(b).is_none() { json[b] = v.clone(); } } } }
            }
            p
        }
        None => project::load_folder(&base)?,
    };
    let c = Config { json };
    let set = Settings {
        width: c.num("width", 480.0), height: c.num("height", 360.0), fps: if c.text("fps", "") == "display" { 0.0 } else { c.num("fps", 30.0) }, turbo: c.flag("turbo", false), fencing: c.flag("fencing", true), limits: c.flag("limits", true),
        max_clones: c.num("maxClones", 300.0) as usize, smooth: c.flag("smooth", true), username: c.text("username", ""),
    };
    let notes = project.notes.clone();
    let silent = script.is_some() || c.flag("mute", false);
    let mut vm = Vm::new(project, set, audio::Audio::new(silent, c.num("volume", 100.0) / 100.0), script.is_some());
    let mut lines = notes;
    if !vm.unknown.is_empty() { lines.push(format!("These blocks do nothing here: {}", vm.unknown.iter().cloned().collect::<Vec<_>>().join(", "))); }
    log(&base, &lines);
    let mut save = save::Save::new(base.join("save.json"), c.list("save"));
    if script.is_none() || c.flag("useSave", false) { save.load(&mut vm); }
    let edits = if sb3.is_none() { save::Edits::new(base.clone(), &vm) } else { None };
    // the editors then say that everything is saved in the mods folder
    if let (true, Some(i)) = (edits.is_some(), vm.global("engine.exe")) { vm.targets[0].vars[i] = value::Value::Num(1.0); }
    let el = EventLoop::new().map_err(|e| e.to_string())?;
    let now = Instant::now();
    let stats = c.flag("stats", false);
    let mut g = Game { stats, meter: (now, 0, 0.0, 0.0, 0.0, 0.0, 0.0), vm, config: c, window: None, context: None, surface: None, render: None, next: now, last_save: now, held: HashMap::new(), typed: String::new(), mouse: (0.0, 0.0), slide: false, size: (1, 1), every: Duration::from_millis(33), save, edits, script, failed: None, warm: (0, 0) };
    #[cfg(windows)]
    unsafe { windows_sys::Win32::Media::timeBeginPeriod(1); }
    el.run_app(&mut g).map_err(|e| e.to_string())?;
    match g.failed.take() { Some(e) => Err(e), None => Ok(()) }
}

fn main() {
    std::panic::set_hook(Box::new(|i| {
        let t = format!("The game stopped because of a mistake in the player.\n\n{i}");
        let _ = std::fs::write(base().join("crash.txt"), &t);
        show_error(&t);
    }));
    if let Err(e) = start() { show_error(&e); std::process::exit(1); }
}
