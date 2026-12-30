//! The case: a black body with plain flat keys. Places are those in the picture it follows, from `ORIGIN` on.
use crate::paint::*;
use eframe::egui::*;

pub const ORIGIN: Vec2 = vec2(394.0, 54.0);
/// What is around the case when it stands alone
const BACK: Rgb = hex(0xdcddde);
/// The face of the case. In the window it goes on to the edges.
const FACE: f32 = 45.0;
/// The small keys, and what is around the round ones
const DARK: f32 = 18.0;
pub const FACE_COLOR: Color32 = Color32::from_gray(FACE as u8);
const GLASS_RGB: Rgb = hex(0xcfe3e3);
pub const GLASS: Color32 = Color32::from_rgb(0xcf, 0xe3, 0xe3);
pub const INK: Color32 = Color32::from_rgb(0x12, 0x12, 0x14);

type Place<'a> = &'a dyn Fn(f32, f32) -> Pos2;

/// A rectangle with the radius of each corner: top left, top right, bottom right, bottom left
fn block(x0: f32, y0: f32, x1: f32, y1: f32, r: [f32; 4]) -> Vec<Point> {
    let mut v = vec![];
    for (k, (cx, cy, r)) in [(x0 + r[0], y0 + r[0], r[0]), (x1 - r[1], y0 + r[1], r[1]), (x1 - r[2], y1 - r[2], r[2]), (x0 + r[3], y1 - r[3], r[3])].into_iter().enumerate() {
        for i in 0..=14 {
            let a = (k as f32 + 2.0 + i as f32 / 14.0) * std::f32::consts::FRAC_PI_2;
            v.push((cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    v
}
/// The body: straight sides that turn gradually into round corners
fn body(inset: f32) -> Vec<Point> {
    let (cx, cy, w, h, r) = (709.0, 709.8, 308.5 - inset, 649.3 - inset, 92.0 - inset * 0.8);
    (0..240).map(|i| {
        let a = (i as f32 + 0.5) * std::f32::consts::TAU / 240.0;
        let q = |v: f32| v.abs().powf(2.0 / 2.35) * r;
        (cx + a.cos().signum() * (w - r + q(a.cos())), cy + a.sin().signum() * (h - r + q(a.sin())))
    }).collect()
}
/// The round edge of the case, and its face with the light on it
fn edge(c: &mut Canvas, u: f32) {
    let level = |v: f32| [v, v, v];
    let m = c.mask(&body(0.0));
    c.fill(&m, |_, _| (level(9.0), 1.0));
    c.rim(&m, 0.0, 2.0, 1.0, level(90.0), 0.5);
    let m = c.mask(&body(6.0));
    c.fill(&m, |_, y| (level(118.0 - 40.0 * step(200.0, 700.0, y)), 1.0));
    let m = c.mask(&body(7.6));
    c.fill(&m, |_, _| (level(14.0), 1.0));
    let m = c.mask(&body(11.0));
    let across = [(411.0, 40.0), (415.0, 55.0), (425.0, 90.0), (432.0, 101.0), (437.0, 97.0), (445.0, 62.0), (451.0, 49.0), (457.0, 45.0), (955.0, 46.0), (966.0, 49.0), (975.0, 81.0), (983.0, 98.0), (988.0, 94.0), (995.0, 63.0), (1003.0, 40.0), (1008.0, 34.0)];
    let rows = [(66.0, 26.0), (75.0, 33.0), (80.0, 38.0), (85.0, 45.0), (90.0, 65.0), (95.0, 80.0), (100.0, 74.0), (105.0, 57.0), (111.0, 46.0), (118.0, 45.0), (1290.0, 44.0), (1310.0, 42.0), (1324.0, 45.0), (1330.0, 50.0), (1335.0, 62.0), (1340.0, 57.0), (1345.0, 39.0), (1349.0, 30.0)];
    // rough where the light falls on it
    let grain = |x: f32, y: f32| {
        let n = (((x * u) as u32).wrapping_mul(0x9e37_79b1) ^ ((y * u) as u32).wrapping_mul(0x85eb_ca6b)).wrapping_mul(0xc2b2_ae35);
        ((n ^ n >> 15).wrapping_mul(0x27d4_eb2f) >> 24) as f32 / 255.0 - 0.5
    };
    c.fill(&m, |x, y| {
        let (side, end) = (along(&across, x), along(&rows, y));
        // near the ends the light on the sides goes round the corner
        let near = step(140.0, 90.0, y) + step(1285.0, 1330.0, y);
        let v = (side + (end - 45.0) * step(415.0, 450.0, x) * step(1002.0, 967.0, x)) * (1.0 - near * 0.35 * (1.0 - step(415.0, 460.0, x) * step(1002.0, 957.0, x)));
        (level(v + grain(x, y) * (1.5 + (v - 45.0).max(0.0) * 0.16)), 1.0)
    });
}
/// The whole case with its keys. The picture has `u` points to a unit.
/// `alone` gives it its round edge, for a page; otherwise its face fills the picture.
pub fn case(w: usize, h: usize, u: f32, alone: bool) -> Canvas {
    let level = |v: f32| [v, v, v];
    let mut c = Canvas::new(w, h, u, (ORIGIN.x, ORIGIN.y), if alone { BACK } else { [FACE; 3] });
    if alone {
        edge(&mut c, u);
    }

    // the solar cell
    let m = c.mask(&block(664.0, 100.0, 947.0, 215.0, [13.0; 4]));
    c.fill(&m, |_, y| (level(28.0 + 12.0 * step(105.0, 210.0, y)), 1.0));
    c.rim(&m, 1.2, 1.2, 0.0, level(80.0), 0.6);
    c.rim(&m, -1.2, -1.2, 0.0, level(78.0), 0.6);
    let m = c.mask(&block(672.5, 110.0, 937.5, 207.0, [5.0; 4]));
    c.fill(&m, |_, _| (hex(0x301d1b), 1.0));
    c.rim(&m, 0.0, 2.4, 1.0, level(0.0), 0.6);
    c.rim(&m, -1.4, 0.0, 0.0, level(110.0), 0.45);

    // the display in its black frame
    let m = c.mask(&block(445.0, 245.0, 969.0, 476.0, [17.0; 4]));
    c.fill(&m, |x, y| {
        let d = (x - 455.0).abs().min((x - 961.0).abs());
        let lit = step(5.0, 0.0, d) * step(256.0, 285.0, y) * step(470.0, 440.0, y);
        (level(17.0 + 120.0 * lit), 1.0)
    });
    c.rim(&m, 0.0, -1.4, 0.0, level(74.0), 0.8);
    c.rim(&m, 1.2, 0.0, 0.0, level(70.0), 0.5);
    c.rim(&m, -1.2, 0.0, 0.0, level(70.0), 0.5);
    let m = c.mask(&block(460.0, 262.0, 955.0, 461.5, [8.0; 4]));
    c.fill(&m, |_, _| (GLASS_RGB, 1.0));
    c.rim(&m, 0.0, 2.0, 2.0, hex(0x4a5555), 0.6);
    c.rim(&m, 1.5, 0.0, 1.0, hex(0x5a6666), 0.5);
    c.rim(&m, -1.5, -1.5, 1.0, hex(0x5a6666), 0.5);

    // the keys: one plain colour each, the round ones and the arrows in a dark ring
    let base = c.mask(&block(633.0, 550.0, 783.5, 664.0, [38.0; 4]));
    c.fill(&base, |_, _| (level(DARK), 1.0));
    for (id, at, size) in crate::places() {
        if matches!(kind(id), Kind::Round | Kind::Arrow) {
            let ring = c.mask(&outline(id, at, size, -3.5));
            c.fill(&ring, |_, _| (level(DARK), 1.0));
        }
        let color = match kind(id) {
            Kind::Round | Kind::Arrow => level(150.0),
            Kind::Small => level(DARK),
            Kind::Number => level(98.0),
            Kind::Green => hex(0x86a63a),
        };
        let m = c.mask(&outline(id, at, size, 0.0));
        c.fill(&m, |_, _| (color, 1.0));
    }
    for &(a, b, foot, color) in TIES {
        for (x, d) in [(a, 7.0), (b, -7.0)] {
            let bar = |c: &mut Canvas, l: f32, r: f32, y0: f32, y1: f32| c.shape(&[(l, y0), (r, y0), (r, y1), (l, y1)], hex(color));
            bar(&mut c, x.min(x + d), x.max(x + d), foot - 12.2, foot - 10.5);
            bar(&mut c, x.min(x + d.signum() * 1.7), x.max(x + d.signum() * 1.7), foot - 12.2, foot - 1.6);
        }
    }
    crate::ink::write(&mut crate::ink::Pen { to: Some(&mut c), math: vec![] });
    c
}
#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Round, Arrow, Small, Number, Green }
pub fn kind(id: &str) -> Kind {
    match id {
        "shift" | "alpha" | "mode" | "on" => Kind::Round,
        "up" | "down" | "left" | "right" => Kind::Arrow,
        "del" | "ac" => Kind::Green,
        "plus" | "minus" | "times" | "divide" | "dot" | "exp" | "ans" | "eq" => Kind::Number,
        d if d.len() == 1 => Kind::Number,
        _ => Kind::Small,
    }
}
/// The edge of a key, `inset` units inside it
pub fn outline(id: &str, c: Vec2, size: Vec2, inset: f32) -> Vec<Point> {
    let (w, h) = (size.x / 2.0 - inset, size.y / 2.0 - inset);
    match kind(id) {
        Kind::Round => (0..90).map(|i| (i as f32 * std::f32::consts::TAU / 90.0).sin_cos()).map(|(s, k)| (c.x + w * k, c.y + h * s)).collect(),
        Kind::Arrow => {
            // flat outside, narrowing towards the middle of the pad
            let half = [(0.0, -1.0), (0.55, -1.0), (0.74, -0.99), (0.93, -0.94), (1.0, -0.78), (1.0, -0.6), (1.0, 0.1), (1.0, 0.32), (0.94, 0.52), (0.78, 0.7), (0.58, 0.9), (0.42, 0.98), (0.24, 1.0)];
            let v: Vec<Point> = half.into_iter().chain(half.into_iter().skip(1).rev().map(|p| (-p.0, p.1))).collect();
            smooth(&v, true).into_iter().map(|(x, y)| match id {
                "up" => (c.x + x * w, c.y + y * h),
                "down" => (c.x + x * w, c.y - y * h),
                "left" => (c.x + y * w, c.y + x * h),
                _ => (c.x - y * w, c.y + x * h),
            }).collect()
        }
        k => {
            let (r, large) = if k == Kind::Small { (6.0, 19.0) } else { (8.0, 23.0) };
            let mut v = [r; 4];
            match id { "calc" | "inv" | "7" => v[0] = large, "integral" | "logk" | "ac" => v[1] = large, "mplus" | "eq" => v[2] = large, "rcl" | "0" => v[3] = large, _ => {} }
            block(c.x - w, c.y - h, c.x + w, c.y + h, v.map(|r| (r - inset).max(1.0)))
        }
    }
}
/// Brackets that tie a name to its key: left and right end, top of the key, colour
const TIES: &[(f32, f32, f32, u32)] = &[
    (461.0, 486.6, 796.7, 0x9c78f0), (499.7, 525.7, 796.7, 0x43a5ec), (587.0, 612.6, 796.7, 0x43a5ec), (674.0, 700.0, 796.7, 0x43a5ec), (760.7, 786.7, 796.7, 0x43a5ec), (847.4, 873.6, 796.7, 0x43a5ec), (935.0, 960.6, 796.7, 0x43a5ec),
    (465.2, 534.0, 1049.2, 0xdcdcdc), (569.6, 641.0, 1049.2, 0xdcdcdc), (471.2, 526.4, 1140.6, 0xdcdcdc), (567.8, 640.6, 1140.6, 0x9c78f0), (680.4, 738.0, 1140.6, 0x43a5ec),
];
/// The signs above the dots: name and middle, or left edge for a letter in a box
pub const SIGNS: [(&str, f32); 18] = [("S", 64.5), ("A", 74.5), ("M", 84.8), ("STO", 101.5), ("RCL", 118.3), ("STAT", 140.8), ("CMPLX", 166.0), ("MAT", 190.4), ("VCT", 208.8), ("D", 225.0), ("R", 235.0), ("G", 245.0), ("FIX", 258.8), ("SCI", 272.8), ("Math", 295.8), ("▼", 313.8), ("▲", 322.6), ("Disp", 337.8)];
pub fn signs(p: &Painter, at: Place, u: f32, on: &[&str]) {
    let y = 283.0;
    for &(s, x) in SIGNS.iter().filter(|s| on.contains(&s.0)) {
        let x = 482.0 + (x - 60.0) * 1.59;
        let write = |c: Color32| {
            let size = if s.len() == 1 && s != "M" { 16.0 } else { 18.0 };
            p.text(at(x, y), Align2::CENTER_CENTER, s, FontId::new(size * u, FontFamily::Name("narrow".into())), c);
        };
        match s {
            "▲" | "▼" => {
                let d = if s == "▲" { 1.0 } else { -1.0 };
                p.add(Shape::convex_polygon(vec![at(x, y - 7.0 * d), at(x + 7.0, y + 7.0 * d), at(x - 7.0, y + 7.0 * d)], INK, Stroke::NONE));
            }
            "S" | "A" | "D" | "R" | "G" => {
                p.rect_filled(Rect::from_min_max(at(x - 6.8, y - 8.0), at(x + 6.8, y + 8.0)), 2.0 * u, INK);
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
