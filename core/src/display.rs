//! The expression editor, and results as a small "rich text" tree that the
//! window draws in natural textbook form.
use crate::data;
use crate::engine::*;
use crate::num::*;

/// What to draw on the LCD
#[derive(Debug, Clone, PartialEq)]
pub enum Rich {
    Text(String),
    Row(Vec<Rich>),
    Frac(Box<Rich>, Box<Rich>),
    /// index, body
    Root(Option<Box<Rich>>, Box<Rich>),
    Sup(Box<Rich>),
    Sub(Box<Rich>),
    /// integral, sum, product or derivative: upper and lower limits, what it is applied to
    Big(char, Box<Rich>, Box<Rich>, Box<Rich>),
    Bars(Box<Rich>),
    /// a bar above
    Over(Box<Rich>),
    /// in brackets
    Group(Box<Rich>),
    /// the whole part of a mixed fraction
    Whole(Box<Rich>),
    /// the power after ×10 in a result
    Exp(i32),
    Cursor { overwrite: bool },
    Empty,
}
use Rich::*;
pub fn text(s: impl Into<String>) -> Rich {
    Text(s.into())
}
fn b(r: Rich) -> Box<Rich> {
    Box::new(r)
}
impl Rich {
    /// Plain text, used by tests and accessibility
    pub fn plain(&self) -> String {
        match self {
            Text(s) => s.clone(),
            Row(v) => v.iter().map(Rich::plain).collect(),
            Frac(a, b) => format!("{}/{}", a.plain(), b.plain()),
            Root(i, x) => format!("{}√{}", i.as_ref().map_or(String::new(), |i| i.plain()), x.plain()),
            Sup(x) => format!("^{}", x.plain()),
            Sub(x) => format!("_{}", x.plain()),
            Big(s, hi, lo, x) => format!("{s}[{},{}]({})", lo.plain(), hi.plain(), x.plain()),
            Bars(x) => format!("|{}|", x.plain()),
            Over(x) => format!("{{{}}}", x.plain()),
            Group(x) => format!("({})", x.plain()),
            Whole(x) => format!("{} ", x.plain()),
            Exp(n) => n.to_string(),
            Cursor { .. } | Empty => String::new(),
        }
    }
}

/* ---------- editor ---------- */
/// Position: the (node, slot) pairs leading to a list, and an index in that list
pub type Path = Vec<(usize, usize)>;
#[derive(Debug, Clone, Default)]
pub struct Editor {
    pub root: Vec<Node>,
    pub path: Path,
    pub i: usize,
    pub overwrite: bool,
    /// the cursor is not drawn
    pub idle: bool,
}
impl Editor {
    pub fn with(nodes: &[Node]) -> Editor {
        Editor { root: nodes.to_vec(), i: nodes.len(), ..Default::default() }
    }
    pub fn clear(&mut self) {
        *self = Editor::default();
    }
    pub fn is_empty(&self) -> bool {
        self.root.is_empty()
    }
    fn list(&mut self) -> &mut Vec<Node> {
        let mut l = &mut self.root;
        for (n, s) in &self.path {
            match &mut l[*n] {
                Node::F(_, slots) => l = &mut slots[*s],
                Node::T(_) => unreachable!("cursor path points at a plain token"),
            }
        }
        l
    }
    pub fn insert(&mut self, t: &str, line: bool) {
        let i = self.i;
        let over = self.overwrite;
        let l = self.list();
        if over && i < l.len() {
            l[i] = tok(t);
        } else {
            l.insert(i, tok(t));
        }
        // the cursor waits where the base goes
        self.i += !(!line && ["²", "³", "⁻¹"].contains(&t) && no_base(&self.list()[..], i)) as usize;
    }
    /// Insert a template. `take` moves the number or bracket before the cursor into the first slot.
    pub fn template(&mut self, k: Kind, take: bool) {
        let mut slots = vec![vec![]; k.slots()];
        let mut j = self.i;
        let end = self.i;
        let l = self.list();
        if take && j > 0 {
            if l[j - 1].is(")") {
                let mut depth = 0;
                while j > 0 {
                    j -= 1;
                    if l[j].is(")") {
                        depth += 1;
                    } else if l[j].text().ends_with('(') {
                        depth -= 1;
                    }
                    if depth == 0 {
                        break;
                    }
                }
            } else if matches!(&l[j - 1], Node::F(k, _) if *k != Kind::Pow) {
                j -= 1;
            } else {
                while j > 0 && (l[j - 1].is_digit() || l[j - 1].is(".") || VARS.contains(&l[j - 1].text()) || ["π", "e", "i", "Ans"].contains(&l[j - 1].text())) {
                    j -= 1;
                }
            }
            slots[0] = l.drain(j..end).collect();
        }
        let slot = (take && !slots[0].is_empty()) as usize;
        l.insert(j, Node::F(k, slots));
        if k == Kind::Pow && no_base(l, j) {
            return; // the cursor waits where the base goes
        }
        self.path.push((j, slot));
        self.i = 0;
    }
    /// Does the cursor stand behind a value that is not written in digits?
    pub fn after_symbol(&mut self) -> bool {
        let i = self.i;
        i > 0 && matches!(&self.list()[i - 1], Node::T(t) if ["π", "e", "Ans", "PreAns", "Ran#"].contains(&t.as_str()) || t.starts_with("const:") || crate::engine::VARS.contains(&t.as_str()))
    }
    /// Does the cursor stand behind a power?
    pub fn after_power(&mut self) -> bool {
        let i = self.i;
        i > 0 && matches!(&self.list()[i - 1], Node::T(t) if ["²", "³", "⁻¹"].contains(&t.as_str())) || i > 0 && matches!(&self.list()[i - 1], Node::F(Kind::Pow, _))
    }
    /// Take what follows a new template into it, up to the next sign
    pub fn take_next(&mut self) {
        let Some((n, slot)) = self.path.last().copied() else { return };
        let path = self.path.clone();
        self.path.pop();
        let l = self.list();
        let mut end = n + 1;
        let mut depth = 0;
        while let Some(x) = l.get(end) {
            let t = x.text();
            if t.ends_with('(') {
                depth += 1;
            } else if depth == 0 && ["+", "−", "×", "÷", "=", ":", ",", ")"].contains(&t) {
                break;
            } else if t == ")" {
                depth -= 1;
                if depth == 0 {
                    end += 1;
                    break;
                }
            }
            end += 1;
        }
        let taken: Vec<Node> = l.drain(n + 1..end).collect();
        if let Node::F(_, s) = &mut l[n] {
            s[slot] = taken;
        }
        (self.path, self.i) = (path, 0);
    }
    /// Go from a new template's first slot to its last
    pub fn last_slot(&mut self) {
        if let Some(p) = self.path.last_mut() {
            p.1 = 1;
            self.i = 0;
        }
    }
    /// Every cursor position in reading order
    fn positions(&self) -> Vec<(Path, usize)> {
        fn walk(l: &[Node], path: &mut Path, out: &mut Vec<(Path, usize)>) {
            for i in 0..=l.len() {
                out.push((path.clone(), i));
                if let Some(Node::F(k, slots)) = l.get(i) {
                    for s in slot_order(*k) {
                        path.push((i, *s));
                        walk(&slots[*s], path, out);
                        path.pop();
                    }
                }
            }
        }
        let mut out = vec![];
        walk(&self.root, &mut vec![], &mut out);
        out
    }
    pub fn step(&mut self, forward: bool) {
        let p = self.positions();
        let k = p.iter().position(|(q, i)| *q == self.path && *i == self.i).unwrap_or(0);
        let k = (k + if forward { 1 } else { p.len() - 1 }) % p.len();
        (self.path, self.i) = p[k].clone();
    }
    /// A closing bracket or comma in one-line notation, where templates look like functions.
    /// Returns true when it only moves the cursor.
    pub fn close(&mut self, t: &str) -> bool {
        let (path, start) = (self.path.clone(), self.i);
        loop {
            let i = self.i;
            let open = self.list()[..i].iter().fold(0, |d, n| if n.is(")") { d - 1 } else { d + n.text().ends_with('(') as i32 });
            let up = self.path.last().copied();
            let Some((n, slot)) = up.filter(|_| open <= 0) else {
                (self.path, self.i) = (path, start);
                return false;
            };
            self.path.pop();
            let (k, slots) = match &self.list()[n] { Node::F(k, s) => (*k, s.len()), _ => return false };
            self.i = n + 1;
            if matches!(k, Kind::Frac | Kind::Mixed) {
                continue;
            }
            if t == "," && slot + 1 < slots {
                self.path.push((n, slot + 1));
                self.i = 0;
            } else if t == "," {
                (self.path, self.i) = (path, start);
                return false;
            }
            return true;
        }
    }
    /// Is there anything after the cursor here?
    pub fn followed(&mut self) -> bool {
        let i = self.i;
        i < self.list().len()
    }
    /// In one-line notation a fraction ends at the next sign, and a second ⌟ makes it a mixed one
    pub fn line_sign(&mut self, a: &str) -> bool {
        while let Some((n, slot)) = self.path.last().copied() {
            let i = self.i;
            if self.list()[..i].iter().any(|n| n.text().ends_with('(')) {
                return false;
            }
            let path = self.path.clone();
            self.path.pop();
            let Node::F(k, s) = &mut self.list()[n] else { return false };
            if a == "frac" {
                if *k == Kind::Frac && slot == 1 && i == s[1].len() {
                    self.path = path[..path.len() - 1].to_vec();
                    if let Node::F(k, s) = &mut self.list()[n] {
                        *k = Kind::Mixed;
                        s.push(vec![]);
                    }
                    (self.path, self.i) = (path, 0);
                    self.path.last_mut().unwrap().1 = 2;
                    return true;
                }
                self.path = path;
                return false;
            }
            if !matches!(k, Kind::Frac | Kind::Mixed) || slot == 0 || s[slot].is_empty() {
                self.path = path;
                return false;
            }
            self.i = n + 1;
        }
        false
    }
    pub fn go(&mut self, end: bool) {
        self.path.clear();
        self.i = if end { self.root.len() } else { 0 };
    }
    fn node_at(&self, path: &[(usize, usize)], n: usize) -> &Node {
        let mut l = &self.root;
        for (n, s) in path {
            if let Node::F(_, slots) = &l[*n] {
                l = &slots[*s];
            }
        }
        &l[n]
    }
    /// Up/down inside fractions and between the limits of ∫ and Σ
    pub fn vertical(&mut self, down: bool) -> bool {
        for depth in (0..self.path.len()).rev() {
            let (n, slot) = self.path[depth];
            let Node::F(k, slots) = self.node_at(&self.path[..depth], n) else { continue };
            let order: &[usize] = match k {
                Kind::Frac => &[0, 1],
                Kind::Mixed => &[1, 2],
                Kind::Int | Kind::Sum | Kind::Prod => {
                    // up goes to the upper limit and down to the lower one
                    let to = if down { 1 } else { 2 };
                    if slot == to {
                        continue;
                    }
                    self.i = if down { slots[to].len() } else { 0 };
                    self.path.truncate(depth);
                    self.path.push((n, to));
                    return true;
                }
                _ => continue,
            };
            let Some(k) = order.iter().position(|x| *x == slot) else { continue };
            let to = if down { order.get(k + 1) } else { k.checked_sub(1).map(|k| &order[k]) };
            if let Some(&to) = to {
                self.i = if down { 0 } else { slots[to].len() };
                self.path.truncate(depth);
                self.path.push((n, to));
                return true;
            }
        }
        false
    }
    pub fn delete(&mut self) {
        if self.i == 0 {
            if self.path.is_empty() {
                if !self.root.is_empty() {
                    self.root.remove(0);
                }
            } else {
                self.unwrap_parent();
            }
            return;
        }
        let i = self.i - 1;
        let l = self.list();
        if let Node::F(_, slots) = &l[i] {
            let last = slots.len() - 1;
            let (len, empty) = (slots[last].len(), slots.iter().all(Vec::is_empty));
            if empty {
                l.remove(i);
                self.i = i;
            } else {
                self.path.push((i, last));
                self.i = len;
            }
        } else {
            l.remove(i);
            self.i = i;
        }
    }
    /// Remove the template around the cursor but keep what was typed inside it
    fn unwrap_parent(&mut self) {
        let (n, slot) = self.path.pop().unwrap();
        let l = self.list();
        if let Node::F(_, slots) = l.remove(n) {
            let before: usize = slots[..slot].iter().map(Vec::len).sum();
            let inner: Vec<Node> = slots.into_iter().flatten().collect();
            l.splice(n..n, inner);
            self.i = n + before;
        }
    }
}
fn slot_order(k: Kind) -> &'static [usize] {
    match k.slots() {
        1 => &[0],
        2 => &[0, 1],
        _ => &[0, 1, 2],
    }
}

/* ---------- expressions ---------- */
/// The digits of base 16 above 9 are bold
pub fn hex_digits(s: &str) -> String {
    s.chars().map(|c| if ('A'..='F').contains(&c) { char::from_u32(0xe011 + c as u32 - 'A' as u32).unwrap() } else { c }).collect()
}
/// How a token is written in the LCD font
pub fn token(t: &str) -> String {
    if let Some((k, v)) = t.split_once(':').filter(|(k, _)| !k.is_empty()) {
        let n = v.parse::<usize>().unwrap_or(1);
        return match k {
            "const" => data::CONSTANTS[n - 1].0.into(),
            "conv" => data::conversion(n).unwrap().0,
            "hex" => hex_digits(v),
            "base" => v.into(),
            "est" => match v { "x" => "Ⓧ", "x1" => "Ⓧ₁", "x2" => "Ⓧ₂", "y" => "Ⓩ", _ => "▸t" }.into(),
            _ => match v {
                "x̄" => "Ⓜ".into(), "ȳ" => "Ⓝ".into(), "a" => "ᴀ".into(), "b" => "ʙ".into(), "c" => "ᴄ".into(), "Med" => "med".into(), "Q1" | "Q3" | "r" | "n" => v.into(),
                "min(x)" => "minX".into(), "max(x)" => "maxX".into(), "min(y)" => "minY".into(), "max(y)" => "maxY".into(),
                v => v.replace('x', "ⓧ").replace('y', "ⓨ"),
            },
        };
    }
    match t {
        "neg" => "-", "e" => "ℯ", "i" => "ⅈ", "x" => "X", "y" => "Y", "nPr" => "℗", "nCr" => "℃", "×10" => "⏨", "⁻¹" => "⁻", "°" => "▫", "▸a+bi" => "▸a+bⅈ", "÷R" => "÷R",
        _ => return t.replace("⁻¹", "⁻"),
    }.into()
}
/// Is there nothing before place i that can be raised to a power?
pub fn no_base(nodes: &[Node], i: usize) -> bool {
    match i.checked_sub(1).map(|j| &nodes[j]) {
        None => true,
        Some(Node::F(..)) => false,
        Some(Node::T(t)) => ["+", "−", "×", "÷", "neg", ",", "=", ":", "nPr", "nCr", "∠", "•"].contains(&t.as_str()) || t.ends_with('('),
    }
}
/// `ed` draws the cursor; `line` uses one-line notation instead of textbook form
pub fn expression(nodes: &[Node], ed: Option<&Editor>, line: bool) -> Rich {
    list(nodes, &mut vec![], ed, line)
}
fn list(nodes: &[Node], path: &mut Path, ed: Option<&Editor>, line: bool) -> Rich {
    let (depth, at) = (path.len(), path.clone());
    let here = ed.filter(|e| e.path == *path && !e.idle);
    let mut out = vec![];
    for i in 0..=nodes.len() {
        // a power that has nothing under it yet
        let lone = !line && nodes.get(i).is_some_and(|n| matches!(n, Node::F(Kind::Pow, _)) || ["²", "³", "⁻¹"].iter().any(|t| n.is(t))) && no_base(nodes, i);
        if let Some(e) = here.filter(|e| e.i == i) {
            out.push(Cursor { overwrite: e.overwrite });
        }
        if lone {
            out.push(Empty);
        }
        match nodes.get(i) {
            Some(Node::T(t)) if !line && ["²", "³", "⁻¹"].contains(&t.as_str()) => out.push(Sup(b(text(match t.as_str() { "²" => "2", "³" => "3", _ => "-1" })))),
            Some(Node::T(t)) => out.push(text(token(t))),
            Some(Node::F(k, s)) => {
                let mut sub = |j: usize| {
                    path.push((i, j));
                    let r = list(&s[j], path, ed, line);
                    path.pop();
                    r
                };
                let open = ed.is_some_and(|e| e.path.len() > depth && e.path[..depth] == at[..] && e.path[depth].0 == i);
                // in one line only the parts that were reached are shown
                let here = ed.filter(|_| open).map_or(0, |e| e.path[depth].1);
                let slots = s.iter().rposition(|x| !x.is_empty()).unwrap_or(0).max(here) + 1;
                out.push(template(*k, &mut sub, line, open, slots));
            }
            None => {}
        }
    }
    if nodes.is_empty() && !path.is_empty() && !line {
        out.push(Empty);
    }
    Row(out)
}
fn template(k: Kind, s: &mut dyn FnMut(usize) -> Rich, line: bool, open: bool, slots: usize) -> Rich {
    let t = text;
    if line {
        let name = match k {
            Kind::Frac => return Row(vec![s(0), t("⌟"), s(1)]),
            Kind::Mixed => return Row(vec![s(0), t("⌟"), s(1), t("⌟"), s(2)]),
            Kind::Root => return Row(vec![s(0), t("ˣ√("), s(1), t(if open { "" } else { ")" })]),
            Kind::Recur => return Over(b(s(0))),
            Kind::Sqrt => "√(",
            Kind::Cbrt => "³√(",
            Kind::Pow => "^(",
            Kind::LogB => "log(",
            Kind::Pow10 => "⑩^(",
            Kind::EPow => "ℯ^(",
            Kind::Abs => "Abs(",
            Kind::Int => "∫(",
            Kind::Deriv => "d/dx(",
            Kind::Sum => "Σ(",
            Kind::Prod => "Π(",
        };
        let mut v = vec![t(name)];
        for j in 0..slots {
            if j > 0 {
                v.push(t(","));
            }
            v.push(s(j));
        }
        // it is closed when the line goes on after it
        if !open {
            v.push(t(")"));
        }
        return Row(v);
    }
    match k {
        Kind::Frac => Frac(b(s(0)), b(s(1))),
        Kind::Mixed => Row(vec![Whole(b(s(0))), Frac(b(s(1)), b(s(2)))]),
        Kind::Sqrt => Root(None, b(s(0))),
        Kind::Cbrt => Root(Some(b(t("3"))), b(s(0))),
        Kind::Root => Root(Some(b(s(0))), b(s(1))),
        Kind::Pow => Sup(b(s(0))),
        Kind::LogB => Row(vec![t("log"), Sub(b(s(0))), Group(b(s(1)))]),
        Kind::Pow10 => Row(vec![t("⑩"), Sup(b(s(0)))]),
        Kind::EPow => Row(vec![t("ℯ"), Sup(b(s(0)))]),
        Kind::Abs => Bars(b(s(0))),
        Kind::Recur => Over(b(s(0))),
        Kind::Int => Big('∫', b(s(2)), b(s(1)), b(s(0))),
        Kind::Sum => Big('Σ', b(s(2)), b(Row(vec![t("𝑥="), s(1)])), b(s(0))),
        Kind::Prod => Big('Π', b(s(2)), b(Row(vec![t("𝑥="), s(1)])), b(s(0))),
        Kind::Deriv => Big('𝑑', b(Empty), b(Row(vec![t("𝑥="), s(1)])), b(s(0))),
    }
}

/* ---------- results ---------- */
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fmt {
    Norm1,
    Norm2,
    Fix(usize),
    Sci(usize),
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// textbook input / exact output
    pub math_in: bool,
    pub exact_out: bool,
    pub angle: Angle,
    pub fmt: Fmt,
    pub mixed: bool,
    pub polar: bool,
    pub comma: bool,
    pub stat_freq: bool,
    pub table_g: bool,
    /// repeating decimals are written with a bar
    pub recur: bool,
    pub contrast: u8,
}
impl Default for Settings {
    fn default() -> Self {
        Settings { math_in: true, exact_out: true, angle: Angle::Deg, fmt: Fmt::Norm1, mixed: false, polar: false, comma: false, stat_freq: false, table_g: true, recur: true, contrast: 5 }
    }
}
impl Settings {
    fn flags(&mut self) -> [&mut bool; 8] {
        [&mut self.math_in, &mut self.exact_out, &mut self.mixed, &mut self.polar, &mut self.comma, &mut self.stat_freq, &mut self.table_g, &mut self.recur]
    }
    /// One line of numbers, for the settings file
    pub fn to_text(mut self) -> String {
        let (f, n) = match self.fmt { Fmt::Norm1 => (0, 0), Fmt::Norm2 => (1, 0), Fmt::Fix(n) => (2, n), Fmt::Sci(n) => (3, n) };
        let mut v = vec![1, self.angle as usize, f, n, self.contrast as usize];
        v.extend(self.flags().map(|b| *b as usize));
        v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")
    }
    pub fn from_text(s: &str) -> Settings {
        let v: Vec<usize> = s.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        let mut out = Settings::default();
        if v.len() != 13 || v[0] != 1 {
            return out;
        }
        out.angle = [Angle::Deg, Angle::Rad, Angle::Gra][v[1].min(2)];
        out.fmt = match v[2] { 1 => Fmt::Norm2, 2 => Fmt::Fix(v[3].min(9)), 3 => Fmt::Sci(v[3].clamp(1, 10)), _ => Fmt::Norm1 };
        out.contrast = v[4].clamp(1, 9) as u8;
        for (b, x) in out.flags().into_iter().zip(&v[5..]) {
            *b = *x == 1;
        }
        out
    }
}
/// How the shown result has been switched with S⇔D, ENG, °'" and FACT
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct View {
    pub decimal: bool,
    /// no bar over the repeating digits
    pub rounded: bool,
    pub eng: Option<i32>,
    pub dms: bool,
    pub factor: bool,
}

fn trim(s: &str) -> String {
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s.to_string() }
}
fn sci_parts(v: f64, digits: usize) -> (String, i32) {
    let s = format!("{v:.*e}", digits - 1);
    let (m, e) = s.split_once('e').unwrap();
    (m.to_string(), e.parse().unwrap())
}
/// Ten significant digits, without an exponent
fn plain10(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let e = sci_parts(v, 10).1;
    trim(&format!("{v:.*}", (9 - e).max(0) as usize))
}
fn punctuate(s: &str, set: &Settings) -> String {
    let (i, f) = s.split_once('.').map_or((s, None), |(i, f)| (i, Some(f)));
    let (sign, digits) = i.strip_prefix('-').map_or(("", i), |d| ("-", d));
    let mut out = String::from(sign);
    out += digits;
    if let Some(f) = f {
        out.push(if set.comma { ',' } else { '.' });
        out += f;
    }
    out
}
fn sci(m: &str, e: i32, set: &Settings) -> Rich {
    Row(vec![text(punctuate(m, set) + if e < 0 { "⓫" } else { "⓾" }), Exp(e)])
}
pub fn eng_exponent(v: f64) -> i32 {
    if v == 0.0 { 0 } else { sci_parts(v, 10).1.div_euclid(3) * 3 }
}
fn decimal(v: f64, set: &Settings, eng: Option<i32>) -> Rich {
    let v = if v == 0.0 { 0.0 } else { v };
    if let (Some(e), true) = (eng, v != 0.0) {
        return sci(&plain10(v / 10f64.powi(e)), e, set);
    }
    let exp = if v == 0.0 { 0 } else { sci_parts(v, 10).1 };
    let auto_sci = || { let (m, e) = sci_parts(v, 10); sci(&trim(&m), e, set) };
    match set.fmt {
        Fmt::Sci(n) => { let (m, e) = sci_parts(v, n); sci(&m, e, set) }
        _ if exp >= 10 => auto_sci(),
        Fmt::Fix(n) => text(punctuate(&format!("{v:.n$}"), set)),
        f if v != 0.0 && exp < if f == Fmt::Norm1 { -2 } else { -9 } => auto_sci(),
        _ => text(punctuate(&plain10(v), set)),
    }
}
/// Fraction, surd or π form, or None when the calculator would show a decimal
fn exact(x: &Num, set: &Settings) -> Option<Rich> {
    let e = x.e.as_ref().filter(|e| !e.is_empty() && e.len() <= 2)?;
    let int = |n: i128| text(n.to_string());
    if x.is_rational() {
        let (n, d) = (e[0].n, e[0].d);
        if d == 1 {
            return None;
        }
        let a = n.abs();
        let whole = if set.mixed && a > d { a / d } else { 0 };
        let rest = a - whole * d;
        let len = |n: i128| n.to_string().len();
        if len(rest) + len(d) + if whole > 0 { len(whole) + 1 } else { 0 } > 9 {
            return None;
        }
        let mut out = vec![];
        if n < 0 {
            out.push(text("-"));
        }
        if whole > 0 {
            out.push(if set.math_in { Whole(b(int(whole))) } else { int(whole) });
        }
        if set.math_in {
            out.push(Frac(b(int(rest)), b(int(d))));
        } else {
            out.push(text(format!("{}{rest}⌟{d}", if whole > 0 { "⌟" } else { "" })));
        }
        return Some(Row(out));
    }
    if !set.math_in || !set.exact_out {
        return None;
    }
    let lcm = e.iter().fold(1i128, |l, t| l / gcd(l, t.d) * t.d);
    let mut p: Vec<(i128, u64, i32)> = e.iter().map(|t| (t.n * (lcm / t.d), t.r, t.p)).collect();
    if lcm >= 100 || p.iter().any(|t| t.0.abs() >= if t.2 != 0 { 1_000_000 } else { 100 } || t.1 >= 1000 || !(0..=1).contains(&t.2)) || (p.len() > 1 && p.iter().any(|t| t.2 != 0)) {
        return None;
    }
    // the rational part goes first
    p.sort_by_key(|t| (t.1 > 1 || t.2 != 0, std::cmp::Reverse(t.1)));
    let piece = |t: &(i128, u64, i32), out: &mut Vec<Rich>| {
        if t.0.abs() != 1 || (t.1 == 1 && t.2 == 0) {
            out.push(int(t.0.abs()));
        }
        if t.1 > 1 {
            out.push(Root(None, b(text(t.1.to_string()))));
        }
        if t.2 == 1 {
            out.push(text("π"));
        }
    };
    let (mut lead, mut body) = (vec![], vec![]);
    if let ([(n, 1, 1)], true) = (&p[..], lcm > 1) {
        if *n < 0 {
            lead.push(text("-"));
        }
        lead.extend([Frac(b(int(n.abs())), b(int(lcm))), text("π")]);
        return Some(Row(lead));
    }
    if p[0].0 < 0 {
        if p.len() == 1 { lead.push(text("-")) } else { body.push(text("-")) }
    }
    piece(&p[0], &mut body);
    if let Some(t) = p.get(1) {
        body.push(text(if t.0 < 0 { "−" } else { "+" }));
        piece(t, &mut body);
    }
    if lcm == 1 { lead.extend(body) } else { lead.push(Frac(b(Row(body)), b(int(lcm)))) }
    Some(Row(lead))
}
pub fn real(x: &Num, set: &Settings, view: View) -> Rich {
    if view.dms {
        let total = (x.v.abs() * 360000.0).round(); // hundredths of a second
        let (d, m, s) = ((total / 360000.0).floor(), (total / 6000.0).floor() % 60.0, (total % 6000.0) / 100.0);
        return text(format!("{}{d}º{m}'{s}\"", if x.v < 0.0 { "-" } else { "" }));
    }
    if view.factor {
        if let Some(f) = prime_factors(x.v) {
            let mut out = vec![];
            for (i, (p, k)) in f.iter().enumerate() {
                out.push(text(format!("{}{p}", if i > 0 { "×" } else { "" })));
                if *k > 1 {
                    out.push(Sup(b(text(k.to_string()))));
                }
            }
            return Row(out);
        }
    }
    if !view.decimal && view.eng.is_none() {
        if let Some(r) = exact(x, set) {
            return r;
        }
    }
    if view.decimal && !view.rounded && view.eng.is_none() {
        if let Some(r) = recurring(x, set) {
            return r;
        }
    }
    decimal(x.v, set, view.eng)
}
/// A fraction whose decimal repeats, with a bar over the part that does
pub fn recurring(x: &Num, set: &Settings) -> Option<Rich> {
    let t = x.e.as_ref().filter(|e| e.len() == 1 && x.is_rational() && set.recur)?;
    exact(x, &Settings { mixed: false, ..*set })?;
    let (n, d) = (t[0].n.abs(), t[0].d);
    let mut rest = n % d;
    let (mut seen, mut digits) = (vec![], String::new());
    while rest != 0 && !seen.contains(&rest) {
        if seen.len() > 60 {
            return None;
        }
        seen.push(rest);
        rest *= 10;
        digits.push(char::from(b'0' + (rest / d) as u8));
        rest %= d;
    }
    let start = seen.iter().position(|r| *r == rest).filter(|_| rest != 0)?;
    let sign = if t[0].n < 0 { "-" } else { "" };
    let point = if set.comma { "," } else { "." };
    Some(Row(vec![text(format!("{sign}{}{point}{}", n / d, &digits[..start])), Over(b(text(&digits[start..])))]))
}
/// Any value; `polar` shows complex numbers as r∠θ
pub fn value(x: &Val, set: &Settings, view: View, polar: bool) -> Rich {
    match x {
        Val::R(n) => real(n, set, view),
        // lists have a screen of their own
        Val::V(_) | Val::M(_) => Empty,
        Val::C(re, im) => {
            if polar {
                if let (Ok(Val::R(r)), Ok(a)) = (absolute(x.clone()), argument(x.clone(), set.angle)) {
                    return Row(vec![real(&r, set, view), text("∠"), real(&a, set, view)]);
                }
            }
            let mut out = vec![];
            if !re.is_zero() {
                out.push(real(re, set, view));
            }
            if im.v < 0.0 {
                out.push(text(if re.is_zero() { "-" } else { "−" }));
            } else if !re.is_zero() {
                out.push(text("+"));
            }
            if im.v.abs() != 1.0 {
                out.push(real(&im.abs(), set, view));
            }
            out.push(text("ⅈ"));
            Row(out)
        }
    }
}
/// Number for a table cell: six signs, where ×10 counts for two. What does not fit is cut off, not rounded.
/// Equations write the sign apart, so there it does not count.
pub fn short(v: f64, sign_apart: bool) -> String {
    let sign = if v < 0.0 { "-" } else { "" };
    let room = if sign_apart { 6 } else { 6 - sign.len() };
    let v = v.abs();
    let (m, e) = sci_parts(v, 10);
    let plain = plain10(v);
    let s = if v == 0.0 || (e >= -2 && plain.split('.').next().unwrap().len() <= room) {
        cut(&plain, room)
    } else {
        cut(&format!("{}⏨{e}", trim(&m)), room)
    };
    format!("{sign}{s}")
}
/// The first signs of a number that fit in `room`; the power of ten stays whole
pub fn cut(s: &str, room: usize) -> String {
    let (m, e) = s.split_once('⏨').map_or((s, None), |(m, e)| (m, Some(e)));
    let room = e.map_or(room, |e| room.saturating_sub(2 + e.trim_start_matches('-').chars().count()));
    let whole = m.chars().count() <= room;
    let m = if whole { m.to_string() } else { trim(&m.chars().take(room).collect::<String>()) };
    e.map_or(m.clone(), |e| format!("{m}⏨{e}"))
}
/// A number as it would be typed, with E for ×10ˣ
pub fn typed(v: f64) -> String {
    let (m, e) = sci_parts(v, 10);
    if v == 0.0 || (-2..10).contains(&e) { plain10(v) } else { format!("{}E{e}", trim(&m)) }
}
