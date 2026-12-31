//! The case: flat shapes in the units of the window, and what is written on every key.
use crate::label::{centred, label, rounded, Label, BOLD, PEN};
use eframe::egui::*;

/// Size of the calculator in its own units; everything scales with the window
pub const SIZE: Vec2 = vec2(773.0, 1292.0);
pub const FACE: Color32 = grey(0x2d);
pub const GLASS: Color32 = Color32::from_rgb(0xd9, 0xe2, 0xd7);
/// The part of the glass that holds the dots
pub const PAPER: Color32 = Color32::from_rgb(0xce, 0xd6, 0xcc);
pub const INK: Color32 = grey(0x0c);
const NUMBER: Color32 = grey(0x62);
const YELLOW: Color32 = Color32::from_rgb(0xf5, 0xd8, 0x71);
const PINK: Color32 = Color32::from_rgb(0xf0, 0x8a, 0x9c);
const SKY: Color32 = Color32::from_rgb(0x78, 0xb4, 0xfa);
const PURPLE: Color32 = Color32::from_rgb(0xb4, 0x9c, 0xff);
const GREEN: Color32 = Color32::from_rgb(0x7d, 0x9d, 0x2d);

pub const fn grey(v: u8) -> Color32 {
    Color32::from_gray(v)
}
type Place<'a> = &'a dyn Fn(f32, f32) -> Pos2;

/// Every key: name, middle, size
pub fn places() -> Vec<(&'static str, Vec2, Vec2)> {
    let mut v = vec![];
    for (id, x) in [("shift", 107.0), ("alpha", 204.0), ("mode", 566.5), ("on", 664.0)] {
        v.push((id, vec2(x, 395.0), vec2(80.0, 80.0)));
    }
    for (id, x, y, w, h) in [("up", 385.5, 389.0, 55.0, 74.0), ("down", 385.5, 491.0, 55.0, 74.0), ("left", 308.5, 440.0, 82.0, 54.5), ("right", 462.5, 440.0, 82.0, 54.5)] {
        v.push((id, vec2(x, y), vec2(w, h)));
    }
    for (y, ids) in [(521.75, "calc integral - - inv logk"), (613.75, "frac sqrt square powk log10 ln"), (705.75, "neg dms hyp sin cos tan"), (797.75, "rcl eng lparen rparen sd mplus")] {
        for (i, id) in ids.split(' ').enumerate().filter(|x| x.1 != "-") {
            v.push((id, vec2(112.5 + 109.4 * i as f32, y), vec2(91.0, 53.5)));
        }
    }
    for (y, ids) in [(907.25, "7 8 9 del ac"), (1014.75, "4 5 6 times divide"), (1122.25, "1 2 3 plus minus"), (1229.75, "0 dot exp ans eq")] {
        for (i, id) in ids.split(' ').enumerate() {
            v.push((id, vec2([124.0, 255.0, 386.5, 516.0, 647.0][i], y), vec2(112.0, 76.5)));
        }
    }
    v
}
const NONE: (&str, Color32) = ("", YELLOW);
/// Written on a key, above it for SHIFT, and above it for ALPHA or a number base
pub fn writing(id: &str) -> (&'static str, &'static str, (&'static str, Color32)) {
    match id {
        "shift" => ("SHIFT", "", NONE),
        "alpha" => ("ALPHA", "", NONE),
        "mode" => ("MODE", "SETUP", NONE),
        "on" => ("ON", "", NONE),
        "calc" => ("CALC", "SOLVE", ("=", PINK)),
        "integral" => ("∫^{□}_{□}■", "d/dx■", (":", PINK)),
        "inv" => ("x^{−1}", "x!", NONE),
        "logk" => ("log_{■}□", "Σ^{□}_{□}■", NONE),
        "frac" => ("■/□", "■■/□", NONE),
        "sqrt" => ("√■", "^{3}√■", NONE),
        "square" => ("x^{2}", "x^{3}", ("DEC", SKY)),
        "powk" => ("x^{■}", "^{■}√□", ("HEX", SKY)),
        "log10" => ("log", "10^{■}", ("BIN", SKY)),
        "ln" => ("ln", "e^{■}", ("OCT", SKY)),
        "neg" => ("(−)", "∠", ("A", PINK)),
        "dms" => ("° ' \"", "FACT", ("B", PINK)),
        "hyp" => ("hyp", "Abs", ("C", PINK)),
        "sin" => ("sin", "sin^{−1}", ("D", PINK)),
        "cos" => ("cos", "cos^{−1}", ("E", PINK)),
        "tan" => ("tan", "tan^{−1}", ("F", PINK)),
        "rcl" => ("RCL", "STO", NONE),
        "eng" => ("ENG", "←", ("i", PURPLE)),
        "lparen" => ("(", "%", NONE),
        "rparen" => (")", ",", ("X", PINK)),
        "sd" => ("S⇔D", "ab/c⇔d/c", ("Y", PINK)),
        "mplus" => ("M+", "M−", ("M", PINK)),
        "7" => ("7", "CONST", NONE),
        "8" => ("8", "CONV", NONE),
        "9" => ("9", "CLR", NONE),
        "del" => ("DEL", "INS", NONE),
        "ac" => ("AC", "OFF", NONE),
        "4" => ("4", "MATRIX", NONE),
        "5" => ("5", "VECTOR", NONE),
        "6" => ("6", "", NONE),
        "times" => ("×", "nPr", NONE),
        "divide" => ("÷", "nCr", NONE),
        "1" => ("1", "STAT", NONE),
        "2" => ("2", "CMPLX", NONE),
        "3" => ("3", "BASE", NONE),
        "plus" => ("+", "Pol", NONE),
        "minus" => ("−", "Rec", NONE),
        "0" => ("0", "Rnd", NONE),
        "dot" => ("•", "Ran#", ("RanInt", PINK)),
        "exp" => ("×10^{x}", "π", ("e", PINK)),
        "ans" => ("Ans", "DRG▶", NONE),
        "eq" => ("=", "", NONE),
        _ => ("", "", NONE),
    }
}
/// How the pair of names above a key is placed: distance from its left and right edges
fn margins(id: &str) -> (f32, f32) {
    match id {
        "integral" => (14.0, 7.0),
        "rparen" | "mplus" => (8.0, 4.0),
        "dot" => (-2.0, -5.0),
        "exp" => (22.0, 22.0),
        "eng" => (16.0, 14.0),
        "calc" | "dms" => (0.0, 3.0),
        "sd" => (0.0, -2.0),
        _ => (3.0, 1.0),
    }
}
/// The whole case. `state` tells whether a key is held down, and whether the mouse is over it.
pub fn case(p: &Painter, u: f32, at: Place, state: &dyn Fn(&str) -> (bool, bool)) {
    label(p, "ClassCalc ES", 26.0 * u, 1.7, 2.5).draw(p, at(54.0, 27.0), Color32::WHITE);
    let name = label(p, "EL-WAZIR CALCULATOR", 21.0 * u, 3.0, PEN);
    let x = name.w;
    name.draw(p, at(718.0, 27.0) - vec2(x, 0.0), PINK);
    p.rect_filled(Rect::from_min_max(at(53.0, 53.0), at(718.0, 325.0)), 42.0 * u, grey(0x14));
    p.rect_filled(Rect::from_min_max(at(83.0, 69.0), at(688.0, 310.5)), 17.0 * u, GLASS);
    p.rect_filled(Rect::from_min_max(at(97.5, 107.5), at(670.5, 298.0)), 0.0, PAPER);

    // what the arrows stand on
    p.rect_filled(Rect::from_center_size(at(385.5, 440.0), vec2(183.0, 139.0) * u), 46.0 * u, grey(0x12));
    for (id, c, size) in places() {
        let (down, over) = state(id);
        if matches!(id, "up" | "down" | "left" | "right") {
            let color = if down { grey(0x74) } else if over { grey(0xa1) } else { grey(0x96) };
            for (grow, color) in [(4.0, grey(0x12)), (0.0, color)] {
                p.add(Shape::Path(epaint::PathShape { points: arrow(id, c, size + Vec2::splat(2.0 * grow)).into_iter().map(|q| at(q.x, q.y)).collect(), closed: true, fill: color, stroke: epaint::PathStroke::NONE }));
            }
            continue;
        }
        let r = Rect::from_center_size(at(c.x, c.y), size * u);
        let (on, shift, second) = writing(id);
        let touched = |c: Color32| if down { c.lerp_to_gamma(Color32::BLACK, 0.25) } else if over { c.lerp_to_gamma(Color32::WHITE, 0.08) } else { c };
        let round = size.x == size.y;
        let big = !round && size.y > 60.0;
        if round {
            p.circle_filled(r.center(), 40.0 * u, grey(0x12));
            p.circle_filled(r.center(), 32.0 * u, touched(grey(0x99)));
        } else {
            let face = if !big { grey(0x12) } else if matches!(id, "del" | "ac") { GREEN } else { NUMBER };
            let c = |wide: bool| ((if wide { 31.0 } else { 10.0 }) * u).round() as u8;
            let radius = CornerRadius { nw: c(matches!(id, "calc" | "inv" | "7")), ne: c(matches!(id, "integral" | "logk" | "ac")), sw: c(matches!(id, "rcl" | "0")), se: c(matches!(id, "mplus" | "eq")) };
            p.rect_filled(r, radius, if down && !big { grey(0x2c) } else { touched(face) });
            let size = match id { "del" | "ac" => 36.0, "exp" | "ans" => 35.0, _ if big => 40.0, "calc" => 23.5, _ => 22.0 } * u;
            centred(p, on, size, r.center(), r.width() - 6.0 * u, if big { PEN } else { 1.75 }, Color32::WHITE);
        }
        let row = match c.y as i32 { 395 => 339.5, 521 => 480.0, 613 => 570.5, 705 => 661.5, 797 => 757.0, 907 => 851.5, 1014 => 961.0, 1122 => 1068.5, _ => 1177.5 };
        let y = at(0.0, row).y;
        let own = if round { on } else { "" };
        let first = match id { "shift" => YELLOW, "alpha" => PINK, _ => Color32::WHITE };
        let mut above: Vec<(Label, Color32)> = [(own, first), (shift, YELLOW), second].into_iter().filter(|x| !x.0.is_empty())
            .map(|(s, c)| (label(p, s, 14.5 * u, if s.len() > 6 { 1.6 } else { 2.0 }, BOLD), c)).collect();
        // A to F stand in brackets that tie them to the key
        let hex = matches!(id, "neg" | "dms" | "hyp" | "sin" | "cos" | "tan");
        let mut ties = vec![];
        if hex {
            ties.push((r.right() - 38.5 * u, r.right() - 4.0 * u, SKY));
        }
        if round && above.len() == 2 {
            // two names of one key, side by side
            let mut x = r.center().x - (above[0].0.w + above[1].0.w + 7.0 * u) / 2.0;
            for (l, c) in above {
                let w = l.w;
                l.draw(p, pos2(x, y), c);
                x += w + 7.0 * u;
            }
        } else if above.len() == 2 {
            let (left, right) = margins(id);
            let (l2, c2) = above.pop().unwrap();
            let (l1, c1) = above.pop().unwrap();
            let x = if id == "neg" {
                ties.push((r.left() + 3.0 * u, r.left() + 38.5 * u, PURPLE));
                r.left() + 20.75 * u - l1.w / 2.0
            } else {
                r.left() + left * u
            };
            l1.draw(p, pos2(x, y), c1);
            let x = if hex { r.right() - 21.0 * u - l2.w / 2.0 } else { r.right() - right * u - l2.w };
            l2.draw(p, pos2(x, y), c2);
        } else if let Some((l, c)) = above.pop() {
            let half = l.w / 2.0;
            l.draw(p, pos2(r.center().x - half, y), c);
            let mode = match id { "4" | "5" | "1" => Some(Color32::WHITE), "2" => Some(PURPLE), "3" => Some(SKY), _ => None };
            if let Some(c) = mode {
                ties.push((r.center().x - half - 13.0 * u, r.center().x + half + 13.0 * u, c));
            }
        }
        for (a, b, c) in ties {
            let top = r.top() - 14.5 * u;
            for (x, d) in [(a, 8.5), (b, -8.5)] {
                p.add(Shape::line(vec![pos2(x + d * u, top), pos2(x, top), pos2(x, r.top())], Stroke::new(2.6 * u, c)));
            }
        }
    }
}
/// The edge of an arrow key: flat outside, narrowing towards the middle of the pad
fn arrow(id: &str, c: Vec2, size: Vec2) -> Vec<Pos2> {
    let (w, h) = if matches!(id, "up" | "down") { (size.x / 2.0, size.y / 2.0) } else { (size.y / 2.0, size.x / 2.0) };
    rounded(&[(pos2(-w, -h), 9.0), (pos2(w, -h), 9.0), (pos2(w, h * 0.42), 16.0), (pos2(w * 0.5, h), 13.0), (pos2(-w * 0.5, h), 13.0), (pos2(-w, h * 0.42), 16.0)], true).into_iter().map(|q| c.to_pos2() + match id {
        "up" => vec2(q.x, q.y),
        "down" => vec2(q.x, -q.y),
        "left" => vec2(q.y, q.x),
        _ => vec2(-q.y, q.x),
    }).collect()
}
/// The signs above the dots: name and place
pub const SIGNS: [(&str, f32); 18] = [("S", 64.5), ("A", 74.5), ("M", 84.8), ("STO", 101.5), ("RCL", 118.3), ("STAT", 140.8), ("CMPLX", 166.0), ("MAT", 190.4), ("VCT", 208.8), ("D", 225.0), ("R", 235.0), ("G", 245.0), ("FIX", 258.8), ("SCI", 272.8), ("Math", 295.8), ("▼", 313.8), ("▲", 322.6), ("Disp", 337.8)];
pub fn signs(p: &Painter, at: Place, u: f32, on: &[&str]) {
    let y = 91.5;
    for (s, x) in SIGNS.into_iter().filter(|s| on.contains(&s.0)) {
        let x = 97.5 + (x - 60.0) * 1.977;
        let write = |c: Color32| {
            let size = if s.len() == 1 && s != "M" { 20.0 } else { 22.5 };
            p.text(at(x, y), Align2::CENTER_CENTER, s, FontId::new(size * u, FontFamily::Name("narrow".into())), c);
        };
        match s {
            "▲" | "▼" => {
                let d = if s == "▲" { 1.0 } else { -1.0 };
                p.add(Shape::convex_polygon(vec![at(x, y - 8.0 * d), at(x + 8.0, y + 8.0 * d), at(x - 8.0, y + 8.0 * d)], INK, Stroke::NONE));
            }
            "S" | "A" | "D" | "R" | "G" => {
                p.rect_filled(Rect::from_min_max(at(x - 8.7, y - 10.0), at(x + 8.7, y + 10.0)), 2.0 * u, INK);
                write(GLASS);
            }
            _ => write(INK),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_sign_of_the_calculator_has_a_place() {
        let mut c = classcalc_es_core::calc::Calc::default();
        for k in "shift mode 6 2 shift 9 ac mode 2 shift mode 8 5".split(' ') {
            c.press(k);
            for s in c.signs() {
                assert!(SIGNS.iter().any(|x| x.0 == s), "{s}");
            }
        }
    }
}
