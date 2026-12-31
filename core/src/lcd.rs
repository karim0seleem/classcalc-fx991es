//! The display: 96 × 31 dots drawn from the state of the calculator.
use crate::calc::*;
use crate::display::{Fmt, expression, hex_digits, real, short, value, Rich, Settings, View};
use crate::font::{write, Face, Pic};
use crate::num::*;

pub const W: i32 = 96;
pub const H: i32 = 31;

/* ---------- formulas ---------- */
/// A bracket from row `top` to `bottom`; it takes six columns
fn bracket(p: &mut Pic, x: i32, top: i32, bottom: i32, open: bool) {
    for y in top..=bottom {
        let edge = (y - top).min(bottom - y).min(if bottom - top < 6 { 1 } else { 2 });
        p.dots.push((x + if open { 4 - edge } else { 2 + edge }, y));
    }
    p.w = p.w.max(x + 6);
    p.up = p.up.max(1 - top);
    p.down = p.down.max(bottom);
}
/// The same bracket set close to what is in it, as templates have it
fn in_brackets(p: &mut Pic, inside: &Pic) {
    let x = p.w;
    bracket(p, x, 1 - inside.up, inside.down, true);
    p.add(inside, x + 6, 0);
    bracket(p, x + 6 + inside.w - inside.tuck, 1 - inside.up, inside.down, false);
    p.w = x + inside.w + 12;
}
pub fn lay(r: &Rich, face: Face) -> Pic {
    match r {
        Rich::Text(s) => write(s, face),
        Rich::Row(v) => row(v, face, &mut 0, false),
        Rich::Frac(a, b) => {
            let (a, b) = (lay(a, Face::Small), lay(b, Face::Small));
            let (w, axis) = (a.w.max(b.w), face.axis());
            let mut p = Pic::default();
            p.fill(1..w + 2, axis..axis + 1);
            p.add(&a, 1 + (w - a.w) / 2, axis - 2 - a.down);
            p.add(&b, 1 + (w - b.w) / 2, axis + 1 + b.up);
            (p.w, p.tuck) = (w + 2, 1);
            p
        }
        Rich::Root(index, x) => {
            let x = lay(x, face);
            let mut p = Pic::default();
            let (top, bottom) = (-x.up - 1, x.down);
            let h = bottom - top + 1;
            let x0 = match index {
                Some(i) => {
                    let i = lay(i, Face::Small);
                    p.add(&i, 1, top + 3 - i.down);
                    i.w - 2
                }
                None => 0,
            };
            let foot = if face == Face::Large { 2 } else { 2 };
            for k in 0..h {
                p.fill(x0 + if k < h / 2 { 4 } else { 3 }..x0 + if k < h / 2 { 5 } else { 4 }, top + k..top + k + 1);
            }
            p.dots.push((x0 + 1, bottom - foot));
            p.dots.push((x0 + 2, bottom - foot + 1));
            p.fill(x0 + 4..x0 + 7 + x.w, top..top + 1);
            p.add(&x, x0 + 5, 0);
            p.w = x0 + 7 + x.w;
            p
        }
        Rich::Sup(x) => {
            let x = lay(x, Face::Small);
            let mut p = Pic::default();
            p.add(&x, 0, if face == Face::Large { -5 } else { -2 } - x.down);
            (p.w, p.slack, p.tuck) = (x.w + 1, 1, 1);
            p
        }
        Rich::Sub(x) => {
            let x = lay(x, Face::Small);
            let mut p = Pic::default();
            p.add(&x, 0, 2);
            p
        }
        Rich::Exp(n) => {
            // the minus sign stands above the 10
            let mut p = Pic::default();
            let y = if face == Face::Large { -3 } else { -2 };
            if *n < 0 {
                p.dots.extend((-4..0).map(|x| (x, y - 3)));
            }
            p.add(&write(&n.abs().to_string(), Face::Small), 0, y);
            p
        }
        Rich::Bars(x) => {
            let x = lay(x, face);
            let mut p = Pic::default();
            p.add(&x, 6, 0);
            for c in [3, 9 + x.w] {
                p.fill(c..c + 1, -x.up..x.down + 1);
            }
            p.w = x.w + 12;
            p
        }
        Rich::Over(x) => {
            let x = lay(x, face);
            let mut p = Pic::default();
            p.add(&x, 1, 0);
            p.fill(1..x.w + 2, -x.up - 1..-x.up);
            p.w = x.w + 2;
            p
        }
        Rich::Group(x) => {
            let mut p = Pic::default();
            in_brackets(&mut p, &lay(x, face));
            p
        }
        Rich::Whole(x) => {
            let x = lay(x, Face::Small);
            let mut p = Pic::default();
            p.add(&x, 1, if face == Face::Large { -2 } else { 0 });
            p
        }
        Rich::Big('∫', hi, lo, x) => {
            let (hi, lo, x) = (lay(hi, Face::Small), lay(lo, Face::Small), lay(x, face));
            let mut p = Pic::default();
            // the sign has one size whatever stands beside it
            let (first, last) = if face == Face::Large { (-14, 4) } else { (-12, 6) };
            p.add(&hi, 6, first + 6 - hi.down);
            p.add(&lo, 6, last - 6 + lo.up);
            // and grows only with high limits
            let (first, last) = (first.min(first + 6 - hi.up - hi.down), last.max(last - 6 + lo.up + lo.down));
            p.dots.extend([(4, first), (3, first + 1), (5, first + 1), (1, last - 1), (3, last - 1), (2, last)]);
            p.fill(3..4, first + 2..last - 1);
            (p.up, p.down) = (p.up.max(1 - first), p.down.max(last));
            let at = 7 + hi.w.max(lo.w);
            p.add(&x, at, 0);
            p.add(&write("𝑑𝑥", face), at + x.w, 0);
            p
        }
        Rich::Big('𝑑', _, lo, x) => {
            let mut p = lay(&Rich::Frac(Box::new(Rich::Text("𝑑".into())), Box::new(Rich::Text("𝑑𝑥".into()))), face);
            let x = lay(x, face);
            in_brackets(&mut p, &x);
            let at = p.w;
            p.fill(at..at + 1, 1 - face.height()..4);
            p.add(&lay(lo, Face::Small), at + 3, 3);
            p
        }
        Rich::Big(c, hi, lo, x) => {
            let (hi, lo, x) = (lay(hi, Face::Small), lay(lo, Face::Small), lay(x, face));
            let sign = write(if *c == 'Σ' { "Ω" } else { "Π" }, face);
            let w = hi.w.max(lo.w).max(8);
            let mut p = Pic::default();
            let top = -face.height();
            p.add(&hi, (w - hi.w) / 2, top - 1 - hi.down);
            p.add(&sign, (w - 8) / 2, 0);
            p.add(&lo, (w - lo.w) / 2, 1 + lo.up);
            p.w = w - 1;
            in_brackets(&mut p, &x);
            p
        }
        Rich::Cursor { overwrite } => {
            let h = if *overwrite { 2 } else { face.height() };
            Pic { up: face.height(), cursor: Some((0, 1 - h, 0, *overwrite)), ..Pic::default() }
        }
        Rich::Empty => {
            let h = face.height();
            let mut p = Pic { w: 6, up: h, ..Pic::default() };
            for y in 1 - h..=0 {
                p.dots.extend((1..6).filter(|x| y == 0 || y == 1 - h || *x == 1 || *x == 5).map(|x| (x, y)));
            }
            p
        }
    }
}
/// Lay out a row from item `i` on. Inside brackets it stops at the one that closes them.
fn row(v: &[Rich], face: Face, i: &mut usize, inside: bool) -> Pic {
    let mut p = Pic { up: face.height(), ..Pic::default() };
    let (mut slack, mut tuck) = (0, 0);
    // the height of what was written last carries the powers after it
    let mut last_up = face.height();
    while let Some(r) = v.get(*i) {
        if inside && matches!(r, Rich::Text(s) if s == ")") {
            break;
        }
        *i += 1;
        let x = p.w;
        match r {
            Rich::Text(s) if s.ends_with('(') => {
                p.add(&write(&s[..s.len() - 1], face), x, 0);
                let b = row(v, face, i, true);
                let x = p.w;
                bracket(&mut p, x, 1 - b.up, b.down, true);
                p.add(&b, x + 6, 0);
                if *i < v.len() {
                    *i += 1;
                    let x = p.w;
                    let nearer = (b.up + b.down > face.height()) as i32;
                    bracket(&mut p, x - nearer, 1 - b.up, b.down, false);
                    p.w = x + 6;
                }
                last_up = b.up;
                (slack, tuck) = (0, 0);
            }
            Rich::Sup(_) => {
                let s = lay(r, face);
                p.add(&s, x, (face.height() - last_up).min(0));
                last_up = s.up;
                (slack, tuck) = (1, 1);
            }
            Rich::Cursor { .. } => p.add(&lay(r, face), x, 0),
            _ => {
                let s = lay(r, face);
                p.add(&s, x, 0);
                last_up = s.up;
                (slack, tuck) = (s.slack, s.tuck);
            }
        }
    }
    (p.slack, p.tuck) = (slack, tuck);
    p
}

/* ---------- the screen ---------- */
pub struct Lcd {
    pub on: Vec<bool>,
    /// the cursor, to be drawn or not as it blinks: left, top, right, bottom
    pub cursor: Option<[i32; 4]>,
    /// the cell of a table that is shown light on dark
    pub cell: Option<[i32; 4]>,
}
impl Lcd {
    fn dot(&mut self, x: i32, y: i32) {
        if (0..W).contains(&x) && (0..H).contains(&y) {
            self.on[(y * W + x) as usize] = true;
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
            self.cursor = Some([c + x + line as i32, top + y, c + x + if line { 6 } else { 2 }, bottom + y + 1]);
        }
    }
    fn write(&mut self, s: &str, face: Face, x: i32, y: i32) {
        self.draw(&write(s, face), x, y, 0..W);
    }
    /// The lines of a menu: row r is one of four
    fn line(&mut self, s: &str, x: i32, r: i32) {
        self.write(s, Face::Small, x, 6 + 8 * r);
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
        if y < p.up {
            for (x, y) in [(48, 0), (47, 1), (48, 1), (49, 1), (47, 2), (48, 2), (49, 2)] {
                l.dot(x, y);
            }
        }
        if y + p.down > H - 1 {
            for (x, y) in [(48, 30), (47, 29), (48, 29), (49, 29), (47, 28), (48, 28), (49, 28)] {
                l.dot(x, y);
            }
        }
    }
    let at = p.cursor.map_or(0, |c| c.0);
    if at <= W - 12 && (p.w <= W) {
        return l.draw(&p, 0, y, 0..W);
    }
    // with more to the right the cursor keeps two columns further left, so that a whole letter is seen after it
    let after = p.w - at > 6;
    let stop = if after { W - 14 } else { W - 12 };
    let shift = if at > stop { stop - at } else { 0 };
    let left = shift < 0;
    let right = p.w + shift > if left && !after { W } else { W - 6 };
    let first = if left { 6 } else { 0 };
    l.draw(&p, shift, y, first..if right { W - 6 } else { W });
    let mark = if face == Face::Large { y.min(9 + p.up - face.height()) } else { y };
    if left {
        l.write("◀", face, 0, mark);
    }
    if right {
        l.write(if p.cursor.is_some() { "▶" } else { "▷" }, face, W - 6, mark);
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
    let y = H - 1 - p.down;
    if p.w <= W {
        let x = W - p.w;
        l.clear(x..W, H - p.up - p.down..H);
        return l.draw(&p, x, y, 0..W);
    }
    l.clear(0..W, H - p.up - p.down..H);
    let shift = scroll * 8;
    let more = p.w - shift > W;
    l.draw(&p, -shift, y, if scroll > 0 { 6 } else { 0 }..if more { W - 6 } else { W });
    // the bar over repeating digits goes on to the edge
    let bar = Pic { dots: p.dots.iter().copied().filter(|d| d.1 < -8).collect(), ..Pic::default() };
    l.draw(&bar, -shift, y, 0..W);
    if scroll > 0 {
        l.write("◀", Face::Large, 0, H - 1);
    }
    if more {
        l.write("▶", Face::Large, W - 6, H - 1);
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
    let mut l = Lcd { on: vec![false; (W * H) as usize], cursor: None, cell: None };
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
                l.line(&format!("Reset {name}"), 18, 1);
                l.line("Press [AC] key", 6, 3);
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
            l.write(&format!("[{s:_<2}]"), Face::Large, W - 24, H - 2);
        }
        Scr::Answers(list, i, view) => {
            let (name, v) = &list[*i];
            l.write(name, Face::Large, 0, 9);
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
                written(&mut l, &e, Face::Large, Some((p.up - 1).clamp(9, 10)));
            } else {
                l.write("Continue:[=]", Face::Large, 0, 9);
            }
            for (name, v, y) in [("X=", *x, 20), ("L−R=", *d, H - 1)] {
                l.clear(0..W, y - 8..y + 1);
                l.write(name, Face::Large, 0, y);
                let p = lay(&beside(v, W - 6 * name.chars().count() as i32, &c.set), Face::Large);
                l.draw(&p, W - p.w, y, 0..W);
            }
        }
        Scr::Ask(a) => {
            if c.ed.is_empty() {
                let (name, v) = c.question(a);
                l.write(&name, Face::Large, 0, 9);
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
        l.write(c.base.name(), Face::Large, W - 18, 20);
        let v = v.map_or("Math ERROR".into(), |v| if c.base == crate::engine::Base::Hex { hex_digits(&v) } else { v.replace('-', "-") });
        return answer(l, &Rich::Text(v), 0);
    }
    match &c.result {
        Some(s) => {
            if let (true, Out::Val(crate::engine::Val::C(re, im))) = (s.split, &s.out) {
                let set = c.shown_set();
                let line = |l: &mut Lcd, r: &Rich, y: i32| {
                    let p = lay(r, Face::Large);
                    l.clear(W - p.w..W, y - p.up + 1..y + 1);
                    l.draw(&p, W - p.w, y, 0..W);
                };
                line(l, &real(re, &set, View { decimal: true, rounded: true, ..View::default() }), 20);
                line(l, &Rich::Row(vec![text_of(if im.v < 0.0 { "−" } else { "+" }), real(&im.abs(), &set, View { decimal: true, rounded: true, ..View::default() }), text_of("ⅈ")]), H - 1);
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
        l.line(&format!("{}:{name}", i + 1), 48 * col as i32, r + row as i32);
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
    let bottom = 5 + 6 * last as i32;
    let edge = |k: usize| 35 + 28 * k as i32;
    // names
    if let List::Mat(i) | List::Vct(i) = list {
        l.write(["A", "B", "C", "Ⓐ"][i], Face::Tiny, 2, 5);
    } else {
        for k in 0..shown {
            let p = write(heads[left + k], Face::Tiny);
            let x = edge(k) - if p.w < 6 { 14 } else { 18 };
            l.draw(&p, x, 5, 0..W);
        }
    }
    // the numbers of the rows
    if !matches!(list, List::Mat(_) | List::Vct(_)) && (table || rows > 1) {
        for k in 0..last {
            let p = write(&(top + k + 1).to_string(), Face::Tiny);
            l.draw(&p, 10 - p.w, 11 + 6 * k as i32, 0..W);
        }
    }
    // lines or brackets
    if table {
        for k in 0..=shown {
            for y in 0..24 {
                l.dot(10 + 28 * k as i32, y);
            }
        }
    } else {
        for y in 6..=bottom {
            l.dot(10, y);
        }
        if left == 0 {
            l.dot(11, 6);
            l.dot(11, bottom);
        }
        if left + shown == cols {
            let x = 38 + 28 * (shown as i32 - 1);
            for y in 6..=bottom {
                l.dot(x, y);
            }
            l.dot(x - 1, 6);
            l.dot(x - 1, bottom);
        }
    }
    for k in 0..last {
        for j in 0..shown {
            let y = 11 + 6 * k as i32;
            let mut dots = Pic::default();
            let mut width = 0;
            if let Some(v) = c.cell(list, top + k, left + j) {
                let (p, w) = small_number(v.as_ref().map(|n| n.v).map_err(|_| ()));
                (dots, width) = (p, w);
            }
            let x = edge(j) - width + 1;
            if (top + k, left + j) == (r, col) {
                l.cell = Some([edge(j) - 23, y - 5, edge(j) + 1, y + 1]);
                for yy in y - 5..=y {
                    for xx in edge(j) - 23..=edge(j) {
                        l.dot(xx, yy);
                    }
                }
                for d in &dots.dots {
                    l.clear(d.0 + x..d.0 + x + 1, d.1 + y..d.1 + y + 1);
                }
            } else {
                l.draw(&dots, x, y, 0..W);
            }
        }
    }
    if let Mode::Ineq(deg, op) = c.mode {
        let s = format!("{}{op}0", if deg == 2 { "aX²+bX+c" } else { "aX³+bX²+cX+d" });
        l.write(&s, Face::Small, W - 6 * s.chars().count() as i32, 18);
    }
    if list == List::Dist {
        l.write(["", "", "", "Bpd", "Bcd", "Ppd", "Pcd"][c.dist], Face::Small, 70, 6);
    }
    if !c.ed.is_empty() {
        return written(l, &expression(&c.ed.root, Some(&c.ed), true), Face::Small, Some(H - 1));
    }
    match c.cell(list, r, col) {
        Some(Ok(n)) => {
            let p = lay(&small_value(&n, &c.set), Face::Small);
            l.draw(&p, W - p.w, H - 1, 0..W);
        }
        Some(Err(_)) => l.write("ERROR", Face::Small, W - 30, H - 1),
        None => {}
    }
}
/// A number in the smallest letters, and its width
fn small_number(v: Result<f64, ()>) -> (Pic, i32) {
    let Ok(v) = v else {
        let p = write("Ⓔ", Face::Tiny);
        let w = p.w - 1;
        return (p, w);
    };
    let s = short(v, false);
    let (m, e) = s.split_once('⏨').map_or((s.as_str(), None), |(m, e)| (m, Some(e)));
    let mut p = write(m, Face::Tiny);
    if let Some(e) = e {
        let x = p.w;
        p.add(&write("⏨", Face::Tiny), x, 0);
        let digits = e.trim_start_matches('-');
        if digits.len() < e.len() {
            p.dots.extend((5..7).map(|k| (x + k, -4)));
        }
        let x = p.w;
        p.add(&write(digits, Face::Tiny), x, 0);
    }
    let w = p.w - 1;
    (p, w)
}
