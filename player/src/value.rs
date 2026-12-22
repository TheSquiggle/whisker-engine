//! Values of Scratch: numbers, texts and booleans, with exactly the casting rules of scratch-vm.
use std::cell::Cell;
use std::rc::Rc;

pub struct Text {
    pub s: Box<str>,
    pub ascii: bool,
    /// 0 = not looked at yet, 1 = a number, 2 = not a number, 3 = empty or only spaces
    kind: Cell<u8>,
    num: Cell<f64>,
}

#[derive(Clone)]
pub enum Value {
    Num(f64),
    Str(Rc<Text>),
    Bool(bool),
}
use Value::*;

thread_local! {
    static EMPTY: Value = Str(Rc::new(Text { s: "".into(), ascii: true, kind: Cell::new(3), num: Cell::new(0.0) }));
    /// All one-letter ASCII texts, so "letter of" never has to allocate.
    static LETTERS: Vec<Value> = (0..128u8).map(|c| Value::text((c as char).to_string())).collect();
}

fn js_space(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

/// Number("...") of JavaScript. None means NaN.
pub fn parse_number(s: &str) -> Option<f64> {
    let t = s.trim_matches(js_space);
    if t.is_empty() {
        return Some(0.0);
    }
    let b = t.as_bytes();
    if b.len() > 2 && b[0] == b'0' {
        let radix = match b[1] { b'x' | b'X' => 16, b'b' | b'B' => 2, b'o' | b'O' => 8, _ => 0 };
        if radix > 0 {
            let mut v = 0.0;
            for c in t[2..].chars() {
                v = v * radix as f64 + c.to_digit(radix)? as f64;
            }
            return Some(v);
        }
    }
    match t {
        "Infinity" | "+Infinity" => return Some(f64::INFINITY),
        "-Infinity" => return Some(f64::NEG_INFINITY),
        _ => {}
    }
    if !b.iter().all(|c| matches!(c, b'0'..=b'9' | b'+' | b'-' | b'.' | b'e' | b'E')) {
        return None;
    }
    t.parse::<f64>().ok()
}

pub fn num_to_string(n: f64) -> String {
    if n == 0.0 {
        return "0".into();
    }
    if n.fract() == 0.0 && n.abs() < 1e15 {
        return (n as i64).to_string();
    }
    if n.is_nan() { return "NaN".into(); }
    if n.is_infinite() { return if n > 0.0 { "Infinity".into() } else { "-Infinity".into() }; }
    ryu_js::Buffer::new().format_finite(n).to_string()
}

impl Text {
    fn look(&self) {
        if self.kind.get() == 0 {
            match parse_number(&self.s) {
                Some(n) => {
                    self.num.set(n);
                    self.kind.set(if n == 0.0 && self.s.chars().all(js_space) { 3 } else { 1 });
                }
                None => self.kind.set(2),
            }
        }
    }
}

impl Value {
    pub fn text<T: Into<Box<str>>>(s: T) -> Value {
        let s: Box<str> = s.into();
        let ascii = s.is_ascii();
        Str(Rc::new(Text { s, ascii, kind: Cell::new(0), num: Cell::new(0.0) }))
    }
    pub fn empty() -> Value { EMPTY.with(|e| e.clone()) }
    pub fn letter(c: u8) -> Value { LETTERS.with(|l| l[c as usize & 127].clone()) }

    #[inline(always)]
    pub fn num(&self) -> f64 {
        match self {
            Num(n) => if n.is_nan() { 0.0 } else { *n },
            Bool(b) => *b as u8 as f64,
            Str(t) => { t.look(); if t.kind.get() == 2 { 0.0 } else { t.num.get() } }
        }
    }
    /// The number for comparing, NaN when it is not one.
    #[inline(always)]
    fn cmp_num(&self) -> f64 {
        match self {
            Num(n) => *n,
            Bool(b) => *b as u8 as f64,
            Str(t) => { t.look(); if t.kind.get() == 1 { t.num.get() } else { f64::NAN } }
        }
    }
    pub fn is_nan_text(&self) -> bool { self.cmp_num().is_nan() }

    #[inline(always)]
    pub fn truthy(&self) -> bool {
        match self {
            Bool(b) => *b,
            Num(n) => !(*n == 0.0 || n.is_nan()),
            Str(t) => !(t.s.is_empty() || &*t.s == "0" || t.s.eq_ignore_ascii_case("false")),
        }
    }
    pub fn string(&self) -> String {
        match self {
            Num(n) => num_to_string(*n),
            Bool(b) => b.to_string(),
            Str(t) => t.s.to_string(),
        }
    }
    /// Runs f with the text, without copying it when it already is one.
    #[inline]
    pub fn with_str<R>(&self, f: impl FnOnce(&str) -> R) -> R {
        match self {
            Str(t) => f(&t.s),
            Bool(b) => f(if *b { "true" } else { "false" }),
            Num(n) => {
                if n.fract() == 0.0 && *n >= 0.0 && *n < 10.0 {
                    let b = [b'0' + *n as u8];
                    return f(std::str::from_utf8(&b).unwrap());
                }
                f(&num_to_string(*n))
            }
        }
    }
    pub fn is_ascii(&self) -> bool { match self { Str(t) => t.ascii, _ => true } }

    /// Length in UTF-16 units, like JavaScript.
    pub fn len(&self) -> usize {
        match self {
            Str(t) => if t.ascii { t.s.len() } else { t.s.encode_utf16().count() },
            v => v.with_str(|s| s.len()),
        }
    }

    pub fn is_int(&self) -> bool {
        match self {
            Num(n) => n.is_nan() || n.fract() == 0.0,
            Bool(_) => true,
            Str(t) => !t.s.contains('.'),
        }
    }
}

/// Cast.compare of scratch-vm
#[inline(always)]
pub fn compare(a: &Value, b: &Value) -> f64 {
    let (x, y) = (a.cmp_num(), b.cmp_num());
    if x.is_nan() || y.is_nan() {
        return compare_text(a, b);
    }
    if x == y { 0.0 } else { x - y }
}

#[inline(always)]
pub fn equal(a: &Value, b: &Value) -> bool {
    if let (Num(x), Num(y)) = (a, b) {
        if !x.is_nan() && !y.is_nan() { return x == y; }
    }
    if let (Str(x), Str(y)) = (a, b) {
        if Rc::ptr_eq(x, y) { return true; }
    }
    compare(a, b) == 0.0
}

fn compare_text(a: &Value, b: &Value) -> f64 {
    let o = a.with_str(|x| b.with_str(|y| {
        if a.is_ascii() && b.is_ascii() {
            let (x, y) = (x.as_bytes(), y.as_bytes());
            for i in 0..x.len().min(y.len()) {
                let (p, q) = (x[i].to_ascii_lowercase(), y[i].to_ascii_lowercase());
                if p != q { return p.cmp(&q); }
            }
            x.len().cmp(&y.len())
        } else {
            x.to_lowercase().encode_utf16().cmp(y.to_lowercase().encode_utf16())
        }
    }));
    o as i32 as f64
}

/// Math.round of JavaScript
#[inline(always)]
pub fn js_round(n: f64) -> f64 { (n + 0.5).floor() }

/// Is this text exactly what the number would look like? Then it can be stored as a number.
pub fn canonical(s: &str) -> Option<f64> {
    let b = s.as_bytes();
    if b.is_empty() || b.len() > 24 || !(b[0].is_ascii_digit() || b[0] == b'-') { return None; }
    let n = parse_number(s)?;
    if num_to_string(n) == s { Some(n) } else { None }
}

/// parseFloat(x.toFixed(10))
#[inline(always)]
pub fn fixed10(x: f64) -> f64 {
    let r = (x * 1e10).round() / 1e10;
    if r == 0.0 { 0.0 } else { r }
}

/// The first number in a text, like parseInt(text, 10)
pub fn parse_int(s: &str) -> Option<f64> {
    let t = s.trim_start_matches(js_space);
    let (neg, t) = match t.strip_prefix('-') { Some(r) => (true, r), None => (false, t.strip_prefix('+').unwrap_or(t)) };
    let d: String = t.chars().take_while(|c| c.is_ascii_digit()).collect();
    if d.is_empty() { return None; }
    let n: f64 = d.parse().ok()?;
    Some(if neg { -n } else { n })
}
