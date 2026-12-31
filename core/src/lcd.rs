//! The display: 192 × 63 dots drawn from the state of the calculator.
use crate::calc::*;
use crate::display::{Fmt, expression, hex_digits, real, short, value, Rich, Settings, View};
use crate::font::{glyph, write, Face, Pic};
use crate::num::*;

pub const W: i32 = 192;
pub const H: i32 = 63;
/// The width of a letter, which is also how far a long result moves at a time
pub const LETTER: i32 = 11;
/// Baseline of the last line
const LAST: i32 = 60;

/* ---------- formulas ---------- */
/// A bracket around something from row `top` to `bottom`
fn bracket(p: &mut Pic, x: i32, top: i32, bottom: i32, open: bool) {
    if top >= 1 - Face::Large.height() && bottom <= 4 {
        return p.add(&write(if open { "(" } else { ")" }, Face::Large), x, 0);
    }
    let left = glyph(Face::Large, '(').map_or(0, |g| (LETTER - g.w) / 2 + g.dots.iter().map(|d| d.0).min().unwrap_or(0)) - 1;
    for y in top..=bottom {
        let k = left + match (y - top).min(bottom - y) { 0 => 3, 1 => 2, 2 | 3 => 1, _ => 0 };
        let k = x + if open { k } else { 7 - k };
        p.fill(k..k + 2, y..y + 1);
    }
    p.w = p.w.max(x + LETTER);
}
/// The rows that are really used by a picture
fn rows(p: &Pic) -> (i32, i32) {
    (p.dots.iter().map(|d| d.1).min().unwrap_or(-11), p.dots.iter().map(|d| d.1).max().unwrap_or(0))
}
fn in_brackets(p: &mut Pic, inside: &Pic) {
    let x = p.w;
    let (top, bottom) = rows(inside);
    bracket(p, x, top, bottom, true);
    p.add(inside, x + LETTER, 0);
    p.w = x + LETTER + inside.w;
    bracket(p, x + LETTER + inside.w, top, bottom, false);
}
pub fn lay(r: &Rich, face: Face) -> Pic {
    let big = face == Face::Large;
    match r {
        Rich::Text(s) => write(s, face),
        Rich::Row(v) => row(v, face, &mut 0, false),
        Rich::Frac(a, b) => {
            let (a, b) = (lay(a, face), lay(b, face));
            let (w, axis) = (a.w.max(b.w), face.axis());
            let mut p = Pic::default();
            p.fill(0..w + 3, axis..axis + 1);
            // every line of large letters has a free row under it
            let low = |p: &Pic| p.down.max(big as i32);
            p.add(&a, 2 + (w - a.w) / 2, axis - 2 - low(&a));
            let y = axis + 2 + b.up;
            p.add(&b, 2 + (w - b.w) / 2, y);
            p.down = p.down.max(y + low(&b));
            p.w = w + 4;
            p
        }
        Rich::Root(index, x) => {
            let x = lay(x, face);
            let mut p = Pic::default();
            let (top, bottom) = (-x.up.max(face.height()) - 1 - big as i32, if x.down <= 1 { 1 } else { x.down + 1 });
            let mut at = 0;
            if let Some(i) = index {
                let i = lay(i, Face::Small);
                p.add(&i, 2, top + 4);
                at = i.w;
            }
            // the hook, from the bottom row up; then a stem with one step, and the roof
            const HOOK: [&[i32]; 9] = [&[5], &[5], &[5], &[4, 5], &[4, 5], &[4, 6], &[2, 4, 6], &[2, 3, 6], &[3, 6]];
            for (n, r) in HOOK.iter().enumerate() {
                p.dots.extend(r.iter().map(|c| (at + c, bottom - n as i32)));
            }
            let step = (top + 1 + bottom - 9).div_euclid(2) + 1;
            p.fill(at + 6..at + 7, step..bottom - 8);
            p.fill(at + 7..at + 8, top..step);
            p.fill(at + 7..at + 11 + x.w, top..top + 1);
            p.add(&x, at + 10, 0);
            p.down = p.down.max(bottom);
            p.w = at + 14 + x.w;
            p
        }
        Rich::Sup(x) => {
            let x = lay(x, Face::Small);
            let mut p = Pic::default();
            p.add(&x, 0, 5 - face.height() - x.down);
            p.w = x.w + 2;
            p
        }
        Rich::Sub(x) => {
            let mut p = Pic::default();
            p.add(&lay(x, Face::Small), 0, 4);
            p
        }
        Rich::Exp(n) => {
            let mut p = Pic::default();
            p.add(&write(&n.to_string(), Face::Small), 0, if big { -5 } else { -3 });
            p.w += 2;
            p
        }
        Rich::Bars(x) => {
            let x = lay(x, face);
            let mut p = Pic::default();
            let (top, bottom) = (-x.up.max(face.height()) - 1, x.down.max(1) + 1);
            p.add(&x, 6, 0);
            for c in [1, 8 + x.w] {
                p.fill(c..c + 2, top..bottom);
            }
            p.w = x.w + 12;
            p
        }
        Rich::Over(x) => {
            let x = lay(x, face);
            let mut p = Pic::default();
            p.add(&x, 0, 0);
            p.fill(0..x.w, -x.up - 1..-x.up);
            p
        }
        Rich::Group(x) => {
            let mut p = Pic::default();
            in_brackets(&mut p, &lay(x, face));
            p
        }
        Rich::Whole(x) => lay(x, face),
        Rich::Big('∫', hi, lo, x) => {
            let (hi, lo, x) = (lay(hi, Face::Small), lay(lo, Face::Small), lay(x, face));
            let mut p = Pic::default();
            p.fill(5..8, -21..-20);
            p.fill(4..6, -20..-4);
            p.fill(7..9, -20..-19);
            p.fill(3..6, -4..-3);
            p.fill(3..5, -3..6);
            p.fill(0..2, 5..6);
            p.fill(1..4, 6..7);
            p.add(&hi, 11, -12 - hi.down);
            p.add(&lo, 11, 8);
            let at = 13 + hi.w.max(lo.w);
            p.add(&x, at, 0);
            p.add(&write("dx", face), at + x.w, 0);
            p
        }
        Rich::Big('𝑑', _, lo, x) => {
            let mut p = lay(&Rich::Frac(Box::new(text_of("d")), Box::new(text_of("dx"))), face);
            in_brackets(&mut p, &lay(x, face));
            let at = p.w;
            p.fill(at..at + 2, -11..11);
            p.add(&lay(lo, Face::Small), at + 5, 8);
            p
        }
        Rich::Big(c, hi, lo, x) => {
            let (hi, lo, x) = (lay(hi, Face::Small), lay(lo, Face::Small), lay(x, face));
            let sign = write(if *c == 'Σ' { "\u{e010}" } else { "Π" }, Face::Large);
            let w = sign.w.max(hi.w).max(lo.w);
            let mut p = Pic::default();
            p.add(&sign, (w - sign.w) / 2, 0);
            p.add(&hi, (w - hi.w) / 2, -13 - hi.down);
            p.add(&lo, (w - lo.w) / 2, 2 + lo.up);
            p.w = w + 1;
            in_brackets(&mut p, &x);
            p
        }
        Rich::Cursor { overwrite } => Pic { up: face.height(), cursor: Some((0, 1 - face.height(), big as i32, *overwrite)), ..Pic::default() },
        Rich::Empty => {
            let (w, h, low) = (face.advance() - 1, face.height(), big as i32);
            let mut p = Pic::default();
            p.fill(0..w, 1 - h..2 - h);
            p.fill(0..w, low..low + 1);
            p.fill(0..1, 1 - h..low);
            p.fill(w - 1..w, 1 - h..low);
            p.w = w + 1;
            p
        }
    }
}
/// Lay out a row from item `i` on. Inside brackets it stops at the one that closes them.
fn row(v: &[Rich], face: Face, i: &mut usize, inside: bool) -> Pic {
    let mut p = Pic { up: face.height(), ..Pic::default() };
    // the height of what was written last carries the powers after it
    let mut last_up = face.height();
    while let Some(r) = v.get(*i) {
        if inside && matches!(r, Rich::Text(s) if s == ")") {
            break;
        }
        *i += 1;
        let x = p.w;
        match r {
            Rich::Text(s) if s.ends_with('(') && face == Face::Large => {
                p.add(&write(&s[..s.len() - 1], face), x, 0);
                let b = row(v, face, i, true);
                let (top, bottom) = rows(&b);
                let x = p.w;
                bracket(&mut p, x, top, bottom, true);
                p.add(&b, x + LETTER, 0);
                p.w = x + LETTER + b.w;
                if *i < v.len() {
                    *i += 1;
                    let x = p.w;
                    bracket(&mut p, x, top, bottom, false);
                }
                last_up = b.up.max(face.height());
            }
            Rich::Sup(_) => {
                let s = lay(r, face);
                p.add(&s, x, (face.height() - last_up).min(0));
                last_up = s.up;
            }
            Rich::Cursor { .. } => p.add(&lay(r, face), x, 0),
            _ => {
                let s = lay(r, face);
                p.add(&s, x, 0);
                last_up = s.up.max(face.height());
            }
        }
    }
    p
}

/* ---------- the screen ---------- */
pub struct Lcd {
    pub on: Vec<bool>,
    /// the cursor, to be drawn or not as it blinks: left, top, right, bottom
    pub cursor: Option<[i32; 4]>,
}
impl Lcd {
    fn dot(&mut self, x: i32, y: i32) {
        if (0..W).contains(&x) && (0..H).contains(&y) {
            self.on[(y * W + x) as usize] = true;
        }
    }
    fn flip(&mut self, x: i32, y: i32) {
        if (0..W).contains(&x) && (0..H).contains(&y) {
            self.on[(y * W + x) as usize] ^= true;
        }
    }
    fn clear(&mut self, x: std::ops::Range<i32>, y: std::ops::Range<i32>) {
        for y in y.start.max(0)..y.end.min(H) {
            for x in x.start.max(0)..x.end.min(W) {
                self.on[(y * W + x) as usize] = false;
            }
        }
    }
    /// Draw with the baseline start at (x, y); only the columns in `see`
    fn draw(&mut self, p: &Pic, x: i32, y: i32, see: std::ops::Range<i32>) {
        for d in &p.dots {
            if see.contains(&(d.0 + x)) {
                self.dot(d.0 + x, d.1 + y);
            }
        }
        if let Some((c, top, bottom, line)) = p.cursor {
            self.cursor = Some(if line { [c + x, bottom + y + 1, c + x + LETTER - 1, bottom + y + 3] } else { let (thin, x) = ((bottom - top < 9) as i32, (c + x).max(1)); [x - 1 + thin, top + y, x + 2, bottom + y + 1] });
        }
    }
    fn write(&mut self, s: &str, face: Face, x: i32, y: i32) {
        self.draw(&write(s, face), x, y, 0..W);
    }
    /// The lines of a menu: row r is one of four
    fn line(&mut self, s: &str, x: i32, r: i32) {
        // the x of a word stands upright
        self.write(&s.replace('x', "ⅹ"), Face::Large, x, 11 + 16 * r);
    }
    /// The dots with the cursor drawn in
    pub fn dots(&self, blink: bool) -> Vec<bool> {
        let mut v = self.on.clone();
        if let (true, Some([x0, y0, x1, y1])) = (blink, self.cursor) {
            for y in y0.max(0)..y1.min(H) {
                for x in x0.max(0)..x1.min(W) {
                    v[(y * W + x) as usize] = true;
                }
            }
        }
        v
    }
}
/// The written line, which moves so that the cursor stays in sight
fn written(l: &mut Lcd, r: &Rich, face: Face, bottom: Option<i32>) {
    let p = lay(r, face);
    let y = match bottom {
        Some(b) => b,
        // a formula that is too high shows the part with the cursor
        None if p.up + p.down > H - 1 => match p.cursor {
            Some(c) if c.2 + p.up > H - 1 => H - 1 - c.2,
            _ => p.up,
        },
        None => p.up,
    };
    if p.up + p.down > H - 1 && p.cursor.is_some() {
        // more above or below
        for k in 0..5 {
            for x in W / 2 - k..=W / 2 + k {
                if y < p.up {
                    l.dot(x, k);
                }
                if y + p.down > H - 1 {
                    l.dot(x, H - 1 - k);
                }
            }
        }
    }
    let at = p.cursor.map_or(0, |c| c.0);
    if at <= W - 2 * LETTER && p.w <= W {
        return l.draw(&p, 0, y, 0..W);
    }
    // with more to the right the cursor keeps further left, so that a whole letter is seen after it
    let after = p.w - at > LETTER;
    let stop = if after { W - 5 * LETTER / 2 } else { W - 3 * LETTER / 2 };
    let shift = if at > stop { stop - at } else { 0 };
    let left = shift < 0;
    let right = p.w + shift > W;
    let first = if left { LETTER } else { 0 };
    l.draw(&p, shift, y, first..if right { W - LETTER } else { W });
    let mark = y.min(12 + p.up - face.height());
    if left {
        l.write("◀", Face::Large, 0, mark);
    }
    if right {
        l.write(if p.cursor.is_some() { "▶" } else { "▷" }, Face::Large, W - LETTER + 1, mark);
    }
}
pub fn result(c: &Calc, s: &Shown) -> Rich {
    let set = c.shown_set();
    let t = |s: String| Rich::Text(s);
    match &s.out {
        Out::Val(v) => value(v, &set, s.view, s.polar),
        Out::Pair(p) => Rich::Row(p.iter().enumerate().flat_map(|(i, (n, v))| [t(format!("{}{}=", if i > 0 { "," } else { "" }, n)), real(v, &set, s.view)]).collect()),
        Out::Rem(q, r) => t(format!("{q},R={r}")),
        Out::Word(w) => t(w.to_string()),
        Out::Base(_) => Rich::Empty,
    }
}
/// The width of the result, for scrolling it
pub fn result_width(c: &Calc) -> i32 {
    c.result.as_ref().map_or(0, |s| lay(&result(c, s), Face::Large).w)
}
/// A result, set to the right and to the bottom
fn answer(l: &mut Lcd, r: &Rich, scroll: i32) {
    let p = lay(r, Face::Large);
    let y = (LAST - p.down + 1).min(LAST);
    if p.w <= W {
        let x = W - p.w;
        l.clear(x..W, y - p.up - 1..H);
        return l.draw(&p, x, y, 0..W);
    }
    l.clear(0..W, y - p.up - 1..H);
    let shift = scroll * LETTER;
    let more = p.w - shift > W;
    l.draw(&p, -shift, y, if scroll > 0 { LETTER } else { 0 }..if more { W - LETTER } else { W });
    // the bar over repeating digits goes on to the edge
    let bar = Pic { dots: p.dots.iter().copied().filter(|d| d.1 < -11).collect(), ..Pic::default() };
    l.draw(&bar, -shift, y, 0..W);
    if scroll > 0 {
        l.write("◀", Face::Large, 0, LAST);
    }
    if more {
        l.write("▶", Face::Large, W - LETTER + 1, LAST);
    }
}
fn small_value(n: &Num, set: &Settings) -> Rich {
    let v = View { decimal: true, rounded: true, ..View::default() };
    real(n, &Settings { exact_out: false, ..*set }, v)
}

/// A number with as many digits as there is room for beside its name
fn beside(v: f64, room: i32, set: &Settings) -> Rich {
    let pic = |v: f64| Num::new(v).map(|n| small_value(&n, set)).unwrap_or(Rich::Empty);
    let least = match set.fmt { Fmt::Norm1 => 1e-2, Fmt::Norm2 => 1e-9, _ => return pic(v) };
    let power = v != 0.0 && !(least..1e10).contains(&v.abs());
    // rounded to ten figures as everywhere, then cut where the room ends
    let ten = format!("{v:.9e}");
    let written = if power { ten } else { format!("{:.11}", ten.parse::<f64>().unwrap_or(v)) };
    let near = |k: usize| {
        let (m, e) = written.split_once('e').unwrap_or((&written, "0"));
        let end = m.find('.').unwrap() + 1 + if power { k } else { k + 4 };
        format!("{}e{e}", &m[..end]).parse().unwrap_or(v)
    };
    (1..=6).rev().map(|k| pic(near(k))).find(|r| lay(r, Face::Large).w <= room).unwrap_or_else(|| pic(near(1)))
}

pub fn show(c: &Calc) -> Lcd {
    let mut l = Lcd { on: vec![false; (W * H) as usize], cursor: None };
    if c.off {
        return l;
    }
    match &c.scr {
        Scr::Menu(m, page) => menu(c, &mut l, m, *page),
        Scr::Error(e) => {
            l.line(match e { Err::Syntax => "Syntax ERROR", Err::Argument => "Argument ERROR", Err::Dimension => "Dimension ERROR", Err::Variable => "Variable ERROR", Err::Timeout => "Time Out", Err::Memory => "Insufficient MEM", Err::CantSolve => "Can't Solve", Err::Stack => "Stack ERROR", _ => "Math ERROR" }, 0, 0);
            l.line("[AC]  :Cancel", 0, 2);
            l.line("[◀][▶]:Goto", 0, 3);
        }
        Scr::Reset(what, done) => {
            let name = ["Setup", "Memory", "All"][what - 1];
            if *done {
                l.line(&format!("Reset {name}"), 33, 1);
                l.line("Press [AC] key", 11, 3);
            } else {
                l.line(&if *what == 2 { "Clear Memory?".into() } else { format!("Reset {name}?") }, 0, 0);
                l.line("[=]   :Yes", 0, 2);
                l.line("[AC]  :Cancel", 0, 3);
            }
        }
        Scr::ClearStat(_) => {
            l.line("Clear Memory?", 0, 0);
            l.line("[=]   :Yes", 0, 2);
            l.line("[AC]  :Cancel", 0, 3);
        }
        Scr::Contrast => {
            l.line("CONTRAST", 0, 0);
            l.line("LIGHT       DARK", 0, 2);
            l.line(" [◀]        [▶]", 0, 3);
        }
        Scr::Number(conv, s) => {
            l.line(if *conv { "CONVERSION" } else { "CONSTANT" }, 0, 0);
            l.line("Number 01~40?", 0, 1);
            l.write(&format!("[{s:_<2}]"), Face::Large, W - 4 * LETTER, LAST);
        }
        Scr::Answers(list, i, view) => {
            let (name, v) = &list[*i];
            l.write(name, Face::Large, 0, 12);
            answer(&mut l, &value(v, &c.shown_set(), *view, c.set.polar), 0);
        }
        Scr::Ineq(form, nums) => {
            if *form != Rich::Empty {
                written(&mut l, form, Face::Large, None);
            }
            answer(&mut l, nums, 0);
        }
        Scr::Solved(x, d, done) => {
            if *done {
                let e = expression(&c.sum, None, c.line());
                let p = lay(&e, Face::Large);
                written(&mut l, &e, Face::Large, Some(p.up.clamp(12, 20)));
            } else {
                l.write("Continue:[=]", Face::Large, 0, 12);
            }
            for (name, v, y) in [("X=", *x, 43), ("L−R=", *d, LAST)] {
                l.clear(0..W, y - 13..y + 3);
                l.write(name, Face::Large, 0, y);
                let p = lay(&beside(v, W - LETTER * name.chars().count() as i32, &c.set), Face::Large);
                l.draw(&p, W - p.w, y, 0..W);
            }
        }
        Scr::Ask(a) => {
            if c.ed.is_empty() {
                let (name, v) = c.question(a);
                l.write(&name, Face::Large, 0, 12);
                answer(&mut l, &small_value(&v, &c.set), 0);
            } else {
                written(&mut l, &expression(&c.ed.root, Some(&c.ed), c.line()), Face::Large, None);
                if matches!(a, Ask::Vars(..)) {
                    answer(&mut l, &small_value(&c.question(a).1, &c.set), 0);
                }
            }
        }
        Scr::Grid(list, r, col) => grid(c, &mut l, *list, *r, *col),
        Scr::Calc => calculation(c, &mut l),
    }
    l
}
fn calculation(c: &Calc, l: &mut Lcd) {
    let mut e = expression(&c.ed.root, Some(&c.ed), c.line());
    if c.mode == Mode::Table {
        e = Rich::Row(vec![text_of(if c.table_g { "g" } else { "f" }), Rich::Text("(".into()), text_of("X"), Rich::Text(")".into()), text_of("="), e]);
        if let Rich::Row(v) = &mut e {
            // one row, so that powers and brackets see what is before them
            if let Some(Rich::Row(inner)) = v.pop() {
                v.extend(inner);
            }
        }
    }
    if c.result.is_some() {
        e = expression(&c.ed.root, None, c.line());
    }
    written(l, &e, Face::Large, None);
    if c.mode == Mode::Base {
        let v = match &c.result { Some(Shown { out: Out::Base(v), .. }) => c.base.check(*v).map(|v| c.base.format(v)), _ => Ok(if c.base == crate::engine::Base::Dec { "0".into() } else { c.base.format(0) }) };
        l.write(c.base.name(), Face::Large, W - 3 * LETTER, 43);
        let v = v.map_or("Math ERROR".into(), |v| if c.base == crate::engine::Base::Hex { hex_digits(&v) } else { v.replace('-', "-") });
        return answer(l, &Rich::Text(v), 0);
    }
    match &c.result {
        Some(s) => {
            if let (true, Out::Val(crate::engine::Val::C(re, im))) = (s.split, &s.out) {
                let set = c.shown_set();
                let line = |l: &mut Lcd, r: &Rich, y: i32| {
                    let p = lay(r, Face::Large);
                    l.clear(W - p.w..W, y - p.up..y + 2);
                    l.draw(&p, W - p.w, y, 0..W);
                };
                line(l, &real(re, &set, View { decimal: true, rounded: true, ..View::default() }), 43);
                line(l, &Rich::Row(vec![text_of(if im.v < 0.0 { "−" } else { "+" }), real(&im.abs(), &set, View { decimal: true, rounded: true, ..View::default() }), text_of("ⅈ")]), LAST);
                return;
            }
            answer(l, &result(c, s), s.scroll);
        }
        None => {
            if let Some(s) = c.idle() {
                answer(l, &text_of(s), 0);
            }
        }
    }
}
fn text_of(s: &str) -> Rich {
    Rich::Text(s.into())
}
fn menu(c: &Calc, l: &mut Lcd, id: &str, page: usize) {
    let m = c.menu(id);
    let mut r = 0;
    if !m.head.is_empty() {
        l.line(m.head, 0, 0);
        r = 1;
    }
    for (i, (name, _)) in m.pages[page].iter().enumerate() {
        let (row, col) = if m.columns == 2 { (i / 2, i % 2) } else { (i, 0) };
        l.line(&format!("{}:{name}", i + 1), W / 2 * col as i32, r + row as i32);
    }
}
/// Rows of numbers with the current one in full below
fn grid(c: &Calc, l: &mut Lcd, list: List, r: usize, col: usize) {
    let (heads, rows) = c.grid(list);
    let cols = heads.len();
    let table = matches!(list, List::Stat | List::Table | List::Dist);
    let see = if table { rows.max(3) } else { rows };
    let top = if table { (r + 1).saturating_sub(3).min(see.saturating_sub(3)) } else { r.saturating_sub(2) };
    let left = (col + 1).saturating_sub(3);
    let shown = 3.min(cols - left);
    let last = 3.min(see - top);
    let base = |k: usize| 22 + 12 * k as i32;
    let bottom = base(last - 1) + 1;
    let edge = |k: usize| 70 + 56 * k as i32;
    // names
    if let List::Mat(i) | List::Vct(i) = list {
        l.write(["A", "B", "C", "Ans"][i], Face::Small, 0, 9);
    } else {
        for k in 0..shown {
            let p = write(heads[left + k], Face::Small);
            l.draw(&p, edge(k) - 25 - p.w / 2, 9, 0..W);
        }
    }
    // the numbers of the rows
    if !matches!(list, List::Mat(_) | List::Vct(_)) && (table || rows > 1) {
        for k in 0..last {
            let p = write(&(top + k + 1).to_string(), Face::Small);
            l.draw(&p, 18 - p.w, base(k), 0..W);
        }
    }
    // lines or brackets
    let mut lines = Pic::default();
    if table {
        for k in 0..=shown as i32 {
            lines.fill(18 + 56 * k..19 + 56 * k, 0..bottom + 1);
        }
    } else {
        lines.fill(19..21, 12..bottom + 1);
        if left == 0 {
            lines.fill(21..23, 12..14);
            lines.fill(21..23, bottom - 1..bottom + 1);
        }
        if left + shown == cols {
            let x = edge(shown - 1) + 4;
            lines.fill(x..x + 2, 12..bottom + 1);
            lines.fill(x - 2..x, 12..14);
            lines.fill(x - 2..x, bottom - 1..bottom + 1);
        }
    }
    l.draw(&lines, 0, 0, 0..W);
    for k in 0..last {
        for j in 0..shown {
            let y = base(k);
            let mut number = Pic::default();
            if let Some(v) = c.cell(list, top + k, left + j) {
                number = small_number(v.as_ref().map(|n| n.v).map_err(|_| ()));
            }
            l.draw(&number, edge(j) - number.w, y, 0..W);
            if (top + k, left + j) == (r, col) {
                for yy in y - 10..=y + 1 {
                    for xx in edge(j) - 48..=edge(j) {
                        l.flip(xx, yy);
                    }
                }
            }
        }
    }
    if let Mode::Ineq(deg, op) = c.mode {
        let s = format!("{}{op}0", if deg == 2 { "aX²+bX+c" } else { "aX³+bX²+cX+d" });
        l.write(&s, Face::Large, W - LETTER * s.chars().count() as i32, 41);
    }
    if list == List::Dist {
        l.write(["", "", "", "Bpd", "Bcd", "Ppd", "Pcd"][c.dist], Face::Large, 140, 13);
    }
    if !c.ed.is_empty() {
        return written(l, &expression(&c.ed.root, Some(&c.ed), true), Face::Large, Some(LAST));
    }
    match c.cell(list, r, col) {
        Some(Ok(n)) => {
            let p = lay(&small_value(&n, &c.set), Face::Large);
            l.draw(&p, W - p.w, LAST, 0..W);
        }
        Some(Err(_)) => l.write("ERROR", Face::Large, W - 5 * LETTER, LAST),
        None => {}
    }
}
/// A number in the small letters
fn small_number(v: Result<f64, ()>) -> Pic {
    let Ok(v) = v else { return write("ERROR", Face::Small) };
    let s = short(v, false);
    let (m, e) = s.split_once('⏨').map_or((s.as_str(), None), |(m, e)| (m, Some(e)));
    let mut p = write(m, Face::Small);
    if let Some(e) = e {
        let x = p.w;
        p.add(&write("⏨", Face::Small), x, 0);
        let digits = e.trim_start_matches('-');
        if digits.len() < e.len() {
            // the minus sign stands above the 10
            p.fill(x + 6..x + 11, -8..-7);
        }
        let x = p.w;
        p.add(&write(digits, Face::Small), x, 0);
    }
    p
}
