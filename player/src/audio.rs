//! Sound: decodes mp3, wav, ogg and flac, and mixes everything with the volume, pitch and pan effects of Scratch.
use crate::project::Source;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

pub struct Pcm { rate: f64, channels: usize, data: Vec<i16>, frames: usize }
pub struct Snd { data: Source, pcm: OnceLock<Option<Pcm>> }
impl Snd { fn get(&self) -> Option<&Pcm> { self.pcm.get_or_init(|| self.data.read().ok().and_then(decode)).as_ref() } }

struct Voice { id: u64, key: usize, target: usize, snd: Arc<Snd>, pos: f64, rate: f64, gain: [f32; 2], goal: [f32; 2], fade: bool, stop_at: f64, release: f32 }
#[derive(Default)]
struct Mixer { voices: Vec<Voice>, out_rate: f64, master: f32 }

struct Pretend { id: u64, key: usize, target: usize, left: f64, rate: f64, at: f64 }

pub struct Audio {
    mixer: Arc<Mutex<Mixer>>,
    stream: Option<cpal::Stream>,
    lost: Arc<AtomicBool>,
    sounds: Vec<Arc<Snd>>,
    pretend: Vec<Pretend>,
    next: u64,
    music: Option<std::collections::HashMap<String, Arc<Snd>>>,
}

/// Length of a sound in seconds. The start of the file usually knows it.
pub fn seconds(bytes: Vec<u8>) -> f64 {
    use symphonia::core::{formats::FormatOptions, io::MediaSourceStream, meta::MetadataOptions, probe::Hint};
    let quick = || -> Option<f64> {
        let mss = MediaSourceStream::new(Box::new(std::io::Cursor::new(bytes.clone())), Default::default());
        let f = symphonia::default::get_probe().format(&Hint::new(), mss, &FormatOptions { enable_gapless: true, ..Default::default() }, &MetadataOptions::default()).ok()?.format;
        let c = &f.default_track()?.codec_params;
        Some(c.n_frames? as f64 / c.sample_rate? as f64)
    };
    quick().or_else(|| decode(bytes.clone()).map(|p| p.frames as f64 / p.rate)).unwrap_or(0.0)
}

fn decode(bytes: Vec<u8>) -> Option<Pcm> {
    use symphonia::core::{audio::SampleBuffer, codecs::DecoderOptions, formats::FormatOptions, io::MediaSourceStream, meta::MetadataOptions, probe::Hint};
    if bytes.is_empty() { return None; }
    let mss = MediaSourceStream::new(Box::new(std::io::Cursor::new(bytes)), Default::default());
    let o = FormatOptions { enable_gapless: true, ..Default::default() };
    let mut f = symphonia::default::get_probe().format(&Hint::new(), mss, &o, &MetadataOptions::default()).ok()?.format;
    let tr = f.default_track()?;
    let id = tr.id;
    let mut d = symphonia::default::get_codecs().make(&tr.codec_params, &DecoderOptions::default()).ok()?;
    let (mut rate, mut channels, mut data) = (44100.0, 1usize, Vec::<i16>::new());
    while let Ok(p) = f.next_packet() {
        if p.track_id() != id { continue; }
        let Ok(b) = d.decode(&p) else { continue };
        if b.frames() == 0 { continue; }
        rate = b.spec().rate as f64;
        channels = b.spec().channels.count().max(1);
        let mut s = SampleBuffer::<i16>::new(b.capacity() as u64, *b.spec());
        s.copy_interleaved_ref(b);
        data.extend_from_slice(s.samples());
    }
    if channels > 2 { data = data.chunks_exact(channels).flat_map(|c| [c[0], c[1]]).collect(); channels = 2; }
    data.shrink_to_fit();
    let frames = data.len() / channels;
    Some(Pcm { rate, channels, data, frames })
}

fn gains(volume: f64, pan: f64) -> [f32; 2] {
    let v = (volume / 100.0) as f32;
    if pan == 0.0 { return [v, v]; }
    let p = (pan + 100.0) / 200.0 * std::f64::consts::FRAC_PI_2;
    [v * p.cos() as f32, v * p.sin() as f32]
}
fn speed(pitch: f64) -> f64 { 2f64.powf(pitch / 120.0) }

impl Mixer {
    fn fill(&mut self, out: &mut [f32], ch: usize) {
        out.fill(0.0);
        let k = 1.0 - (-1.0 / (0.004 * self.out_rate as f32)).exp();
        let (rate, master) = (self.out_rate, self.master);
        self.voices.retain_mut(|v| {
            let Some(p) = v.snd.get() else { return false };
            let step = p.rate / rate * v.rate;
            for o in out.chunks_exact_mut(ch) {
                let i = v.pos as usize;
                if i >= p.frames { return false; }
                let t = (v.pos - i as f64) as f32;
                let j = (i + 1).min(p.frames - 1);
                let (l, r) = if p.channels == 2 {
                    let (a, b, c, d) = (p.data[i * 2] as f32, p.data[j * 2] as f32, p.data[i * 2 + 1] as f32, p.data[j * 2 + 1] as f32);
                    (a + (b - a) * t, c + (d - c) * t)
                } else { let (a, b) = (p.data[i] as f32, p.data[j] as f32); let x = a + (b - a) * t; (x, x) };
                for c in 0..2 { v.gain[c] += (v.goal[c] - v.gain[c]) * k; }
                if v.stop_at > 0.0 { v.stop_at -= 1.0; if v.stop_at <= 0.0 { v.release = (1.0 / (0.35 * rate)) as f32; } }
                if v.release > 0.0 { for c in 0..2 { v.goal[c] = (v.goal[c] - v.release).max(0.0); } if v.gain[0] + v.gain[1] < 0.001 { return false; } }
                let (l, r) = (l * v.gain[0] * master / 32768.0, r * v.gain[1] * master / 32768.0);
                if ch >= 2 { o[0] += l; o[1] += r; } else { o[0] += (l + r) * 0.5; }
                v.pos += step;
            }
            !(v.fade && v.gain[0] + v.gain[1] < 0.002)
        });
        for o in out.iter_mut() { *o = o.clamp(-1.0, 1.0); }
    }
}

impl Audio {
    /// silent: no sound card is used (tests), but everything still takes as long as it would.
    pub fn new(silent: bool, master: f64) -> Audio {
        let mut a = Audio { mixer: Arc::new(Mutex::new(Mixer { voices: vec![], out_rate: 48000.0, master: master as f32 })), stream: None, lost: Arc::new(AtomicBool::new(false)), sounds: vec![], pretend: vec![], next: 1, music: None };
        if !silent { a.open(); }
        a
    }
    fn open(&mut self) {
        self.stream = None;
        self.lost.store(false, Ordering::Relaxed);
        let Some(dev) = cpal::default_host().default_output_device() else { return };
        let Ok(cfg) = dev.default_output_config() else { return };
        let (ch, fmt) = (cfg.channels() as usize, cfg.sample_format());
        let mut c: cpal::StreamConfig = cfg.clone().into();
        c.buffer_size = cpal::BufferSize::Default;
        if let Ok(mut m) = self.mixer.lock() { m.out_rate = c.sample_rate.0 as f64; }
        let lost = self.lost.clone();
        let err = move |_| lost.store(true, Ordering::Relaxed);
        let m = self.mixer.clone();
        let mut buf: Vec<f32> = vec![];
        macro_rules! typed { ($t:ty, $f:expr) => {{ dev.build_output_stream(&c, move |out: &mut [$t], _: &_| { buf.resize(out.len(), 0.0); if let Ok(mut m) = m.lock() { m.fill(&mut buf, ch); } for (o, s) in out.iter_mut().zip(&buf) { *o = $f(*s); } }, err, None) }}; }
        let s = match fmt {
            cpal::SampleFormat::F32 => typed!(f32, |s: f32| s),
            cpal::SampleFormat::I16 => typed!(i16, |s: f32| (s * 32767.0) as i16),
            cpal::SampleFormat::U16 => typed!(u16, |s: f32| (s * 32767.0 + 32768.0) as u16),
            cpal::SampleFormat::I32 => typed!(i32, |s: f32| (s as f64 * 2147483647.0) as i32),
            cpal::SampleFormat::U8 => typed!(u8, |s: f32| (s * 127.0 + 128.0) as u8),
            _ => return,
        };
        if let Ok(s) = s { if s.play().is_ok() { self.stream = Some(s); } }
    }
    /// Headphones pulled out? Then the next sound card is used.
    pub fn check(&mut self) { if self.lost.load(Ordering::Relaxed) { self.open(); } }

    pub fn add(&mut self, data: Source) -> usize { self.sounds.push(Arc::new(Snd { data, pcm: OnceLock::new() })); self.sounds.len() - 1 }
    /// Decodes everything in the background, so no song has to wait later.
    pub fn prepare(&self) {
        let l = self.sounds.clone();
        std::thread::spawn(move || { use rayon::prelude::*; l.par_iter().for_each(|s| { s.get(); }); });
    }

    pub fn play(&mut self, key: usize, target: usize, volume: f64, pitch: f64, pan: f64, now: f64) -> u64 {
        self.next += 1;
        let snd = self.sounds[key].clone();
        let len = snd.get().map_or(0.0, |p| p.frames as f64 / p.rate * 1000.0);
        if self.stream.is_none() {
            self.pretend.retain(|p| p.key != key);
            self.pretend.push(Pretend { id: self.next, key, target, left: len, rate: speed(pitch), at: now });
        } else if let Ok(mut m) = self.mixer.lock() {
            for v in m.voices.iter_mut().filter(|v| v.key == key) { v.fade = true; v.goal = [0.0; 2]; v.key = usize::MAX; v.id = 0; }
            let g = gains(volume, pan);
            m.voices.push(Voice { id: self.next, key, target, snd, pos: 0.0, rate: speed(pitch), gain: g, goal: g, fade: false, stop_at: 0.0, release: 0.0 });
        }
        self.next
    }
    pub fn change(&mut self, target: usize, volume: f64, pitch: f64, pan: f64, now: f64) {
        for p in self.pretend.iter_mut().filter(|p| p.target == target) { p.left -= (now - p.at) * p.rate; p.at = now; p.rate = speed(pitch); }
        if self.stream.is_some() { if let Ok(mut m) = self.mixer.lock() { for v in m.voices.iter_mut().filter(|v| v.target == target && !v.fade) { v.goal = gains(volume, pan); v.rate = speed(pitch); } } }
    }
    pub fn playing(&mut self, id: u64, now: f64) -> bool {
        if self.stream.is_none() { self.pretend.retain(|p| p.left - (now - p.at) * p.rate > 0.0); return self.pretend.iter().any(|p| p.id == id); }
        self.mixer.lock().map_or(false, |m| m.voices.iter().any(|v| v.id == id))
    }
    pub fn stop_voice(&mut self, id: u64) {
        self.pretend.retain(|p| p.id != id);
        if let Ok(mut m) = self.mixer.lock() { for v in m.voices.iter_mut().filter(|v| v.id == id) { v.fade = true; v.goal = [0.0; 2]; v.key = usize::MAX; v.id = 0; } }
    }
    pub fn forget_voice(&mut self, _id: u64) {}
    pub fn stop_all(&mut self) {
        self.pretend.clear();
        if let Ok(mut m) = self.mixer.lock() { for v in m.voices.iter_mut() { v.fade = true; v.goal = [0.0; 2]; v.key = usize::MAX; v.id = 0; } }
    }

    fn sample(&mut self, dir: &str) -> Vec<(f64, Arc<Snd>)> {
        let m = self.music.get_or_insert_with(|| {
            let mut m = std::collections::HashMap::new();
            if let Ok(mut z) = zip::ZipArchive::new(std::io::Cursor::new(&include_bytes!("../data/music.zip")[..])) {
                for i in 0..z.len() { if let Ok(mut f) = z.by_index(i) { let mut v = vec![]; if std::io::Read::read_to_end(&mut f, &mut v).is_ok() { m.insert(f.name().trim_start_matches("./").to_string(), Arc::new(Snd { data: Source::Bytes(Arc::from(v)), pcm: OnceLock::new() })); } } }
            }
            m
        });
        let mut l: Vec<(f64, Arc<Snd>)> = m.iter().filter_map(|(k, v)| { let r = k.strip_prefix(dir)?; let n: String = r.trim_start_matches('/').chars().take_while(|c| c.is_ascii_digit()).collect(); if dir.ends_with('-') || r.starts_with('/') || dir == "drums/" { Some((n.parse().unwrap_or(60.0), v.clone())) } else { None } }).collect();
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        l
    }
    fn shot(&mut self, snd: Arc<Snd>, rate: f64, volume: f64, ms: f64) {
        if let Ok(mut m) = self.mixer.lock() { let stop = ms / 1000.0 * m.out_rate; let g = gains(volume, 0.0); m.voices.push(Voice { id: 0, key: usize::MAX, target: usize::MAX, snd, pos: 0.0, rate, gain: g, goal: g, fade: false, stop_at: stop, release: 0.0 }); }
    }
    pub fn drum(&mut self, n: f64, volume: f64) {
        if self.stream.is_none() { return; }
        let k = (n.round() - 1.0).rem_euclid(18.0) + 1.0;
        if let Some(s) = self.sample("drums/").into_iter().find(|s| s.0 == k) { self.shot(s.1, 1.0, volume, 0.0); }
    }
    pub fn note(&mut self, instrument: f64, note: f64, ms: f64, volume: f64) {
        if self.stream.is_none() { return; }
        let name = { self.sample("drums/"); let p = format!("instruments/{}-", instrument as i64 + 1); self.music.as_ref().and_then(|m| m.keys().find(|k| k.starts_with(&p)).map(|k| k[..k.rfind('/').unwrap()].to_string())) };
        let Some(name) = name else { return };
        let l = self.sample(&name);
        if let Some(s) = l.iter().rev().find(|s| note >= s.0).or(l.first()) { self.shot(s.1.clone(), 2f64.powf((note - s.0) / 12.0), volume, ms.max(1.0)); }
    }
}
