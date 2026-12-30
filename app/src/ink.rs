//! The writing on the case: round plain letters drawn as pen strokes, and small formulas.
//! Letters are in units of a tenth of the height of a capital, from 0 at its top to 10 at its foot.
use crate::paint::*;

/// Width and strokes. `M` starts a stroke, `L` goes on to a point,
/// `A` cx,cy,rx,ry,from,to is part of an oval in degrees (0 right, 90 down), `D` x,y a dot.
fn letter(c: char) -> Option<(f32, &'static str)> {
    Some(match c {
        '0' => (6.2, "A3.1,5,3.1,5,0,360"),
        '1' => (3.4, "M0,2.2 L2.9,0 L2.9,10"),
        '2' => (6.0, "A2.9,2.9,2.8,2.9,-165,38 L0,10 L6,10"),
        '3' => (5.9, "A2.8,2.4,2.4,2.4,-155,90 L1.9,4.8 M2.8,4.8 A2.8,7.4,3,2.6,-90,155"),
        '4' => (6.6, "M4.8,10 L4.8,0 L0,7.2 L6.6,7.2"),
        '5' => (6.0, "M5.4,0 L1.1,0 L0.7,4.7 A2.8,6.9,3.1,3.1,-135,145"),
        '6' => (6.2, "A3.1,6.8,3.1,3.2,0,360 M4.4,0 L0.6,5"),
        '7' => (6.0, "M0,0 L6,0 L2,10"),
        '8' => (6.0, "A3,2.35,2.4,2.35,0,360 A3,7.35,3,2.65,0,360"),
        '9' => (6.2, "A3.1,3.2,3.1,3.2,0,360 M1.8,10 L5.6,5"),
        'A' => (8.6, "M0,10 L4.3,0 L8.6,10 M1.6,6.5 L7,6.5"),
        'B' => (6.2, "M0,4.7 L0,0 L2.9,0 A2.9,2.35,2.5,2.35,-90,90 L0,4.7 L0,10 L3.2,10 A3.2,7.35,2.9,2.65,90,-90"),
        'C' => (8.2, "A4.9,5,4.9,5,-45,-315"),
        'D' => (7.8, "M0,0 L0,10 L2.9,10 A2.9,5,4.9,5,90,-90 L0,0"),
        'E' => (5.6, "M5.6,0 L0,0 L0,10 L5.8,10 M0,4.8 L5.2,4.8"),
        'F' => (5.2, "M5.4,0 L0,0 L0,10 M0,5 L4.9,5"),
        'G' => (8.7, "A4.9,5,4.9,5,-47,-318 L8.6,5.5 L5.5,5.5"),
        'H' => (7.2, "M0,0 L0,10 M7.2,0 L7.2,10 M0,4.8 L7.2,4.8"),
        'I' => (0.4, "M0.2,0 L0.2,10"),
        'L' => (5.0, "M0,0 L0,10 L5.1,10"),
        'M' => (8.8, "M0,10 L0,0 L4.4,7.2 L8.8,0 L8.8,10"),
        'N' => (7.4, "M0,10 L0,0 L7.4,10 L7.4,0"),
        'O' => (9.8, "A4.9,5,4.9,5,0,360"),
        'P' => (5.8, "M0,10 L0,0 L3,0 A3,2.75,2.8,2.75,-90,90 L0,5.5"),
        'R' => (6.0, "M0,10 L0,0 L2.9,0 A2.9,2.7,2.7,2.7,-90,90 L0,5.4 M3,5.4 L6.1,10"),
        'S' => (5.6, "A2.9,2.45,2.5,2.45,-35,-250 L3.8,5.3 A2.7,7.45,2.8,2.55,-55,150"),
        'T' => (6.6, "M0,0 L6.6,0 M3.3,0 L3.3,10"),
        'U' => (7.0, "M0,0 L0,6.4 A3.5,6.5,3.5,3.5,180,0 L7,0"),
        'V' => (7.8, "M0,0 L3.9,10 L7.8,0"),
        'W' => (11.4, "M0,0 L2.9,10 L5.7,0.4 L8.5,10 L11.4,0"),
        'X' => (6.8, "M0.2,0 L6.8,10 M6.6,0 L0,10"),
        'Y' => (7.0, "M0,0 L3.5,5 L7,0 M3.5,5 L3.5,10"),
        'Z' => (6.4, "M0.2,0 L6.2,0 L0,10 L6.5,10"),
        'a' => (4.9, "A2.5,5.3,2.2,2.1,-155,0 L4.7,10 M4.7,6.4 L2.5,6.4 A2.5,8.2,2.4,1.8,-90,-270 A2.5,7.8,2.2,2.2,90,0"),
        'b' => (6.2, "M0,-0.6 L0,10 M0,6.6 A3.1,6.6,3.1,3.4,180,540"),
        'c' => (5.2, "A3.2,6.6,3.2,3.4,-48,-312"),
        'd' => (6.2, "M6.2,-0.6 L6.2,10 M6.2,6.6 A3.1,6.6,3.1,3.4,0,360"),
        'e' => (6.0, "M0.1,6.4 L6,6.4 A3.05,6.6,3,3.4,-4,-320"),
        'f' => (3.4, "A3.2,1.4,1.7,1.9,-70,-180 L1.5,10 M0,3.3 L3.4,3.3"),
        'g' => (6.2, "M6.2,3.2 L6.2,10.2 A3.1,10.4,3.1,2.7,0,145 M6.2,6.6 A3.1,6.6,3.1,3.4,0,360"),
        'h' => (5.2, "M0,-0.6 L0,10 M0,6.1 A2.6,5.9,2.6,2.7,180,360 L5.2,10"),
        'i' => (0.4, "M0.2,3.2 L0.2,10 D0.2,0.7"),
        'l' => (0.4, "M0.2,-0.6 L0.2,10"),
        'n' => (5.2, "M0,3.2 L0,10 M0,6.1 A2.6,5.9,2.6,2.7,180,360 L5.2,10"),
        'o' => (6.4, "A3.2,6.6,3.2,3.4,0,360"),
        'p' => (6.2, "M0,3.2 L0,13.2 M0,6.6 A3.1,6.6,3.1,3.4,180,540"),
        'r' => (3.2, "M0,3.2 L0,10 M0,6.4 A2.8,6.4,2.8,3.2,180,280"),
        's' => (4.4, "A2.3,4.9,2,1.75,-30,-250 L2.9,6.8 A2.2,8.3,2.1,1.7,-60,150"),
        't' => (3.5, "M1.4,1.2 L1.4,8.3 A3.1,8.3,1.7,1.7,180,75 M0,3.3 L3.5,3.3"),
        'x' => (5.4, "M0.2,3.3 L5.3,10 M5.1,3.3 L0,10"),
        'y' => (5.8, "M0,3.2 L2.9,9.9 M5.8,3.2 L2.7,11 A1.1,10.9,1.7,2.2,10,110"),
        '(' => (2.2, "A5.3,5,5,7,-130,-230"),
        ')' => (2.2, "A-3.1,5,5,7,-50,50"),
        '-' => (3.2, "M0,5.4 L3.2,5.4"),
        '−' => (4.6, "M0,5.2 L4.6,5.2"),
        '+' => (7.6, "M0,5.3 L7.6,5.3 M3.8,1.5 L3.8,9.1"),
        '×' => (6.0, "M0.4,3.2 L5.8,8.8 M5.8,3.2 L0.4,8.8"),
        '!' => (1.4, "M1,0 L0.6,6.8 D0.4,9.4"),
        '#' => (7.0, "M2.9,0.4 L1.6,9.8 M5.7,0.4 L4.4,9.8 M0.6,3.4 L7,3.4 M0.1,6.6 L6.5,6.6"),
        '%' => (8.6, "A1.9,2.4,1.9,2.2,0,360 A6.7,7.6,1.9,2.2,0,360 M7,0 L1.6,10"),
        ' ' => (2.4, ""),
        _ => return None,
    })
}
fn numbers(s: &str) -> Vec<f32> {
    s.split(',').map(|n| n.parse().unwrap_or_else(|_| panic!("{s}"))).collect()
}
/// The strokes and dots of a path, each point passed through `to`
fn trace(s: &str, to: &dyn Fn(f32, f32) -> Point) -> (Vec<Vec<Point>>, Vec<Point>) {
    let (mut lines, mut dots): (Vec<Vec<Point>>, _) = (vec![], vec![]);
    let mut open = false;
    for t in s.split_whitespace() {
        let v = numbers(&t[1..]);
        match &t[..1] {
            "M" => { lines.push(vec![to(v[0], v[1])]); open = true }
            "L" => lines.last_mut().expect("a stroke").push(to(v[0], v[1])),
            "D" => dots.push(to(v[0], v[1])),
            _ => {
                if !open {
                    lines.push(vec![]);
                }
                let n = ((v[5] - v[4]).abs() / 9.0).ceil() as usize;
                let l = lines.last_mut().unwrap();
                l.extend((0..=n).map(|i| (v[4] + (v[5] - v[4]) * i as f32 / n as f32).to_radians()).map(|a| to(v[0] + v[2] * a.cos(), v[1] + v[3] * a.sin())));
                // after a full oval the next one starts afresh
                open = (v[5] - v[4]).abs() < 359.0;
            }
        }
    }
    (lines, dots)
}
/// A slanted letter of a formula, which is set in the italic letters of the system
#[derive(Clone, Debug, PartialEq)]
pub struct Math {
    pub c: char,
    /// left end and foot
    pub at: Point,
    pub size: f32,
    pub color: u32,
}
/// Width of the slanted letters for a size of 1
fn advance(c: char) -> f32 {
    match c { 'π' => 0.5, 'i' => 0.278, _ => 0.444 }
}
pub struct Pen<'a> {
    /// without a canvas only the slanted letters are collected
    pub to: Option<&'a mut Canvas>,
    pub math: Vec<Math>,
}
#[derive(Clone, Copy)]
pub struct Style {
    /// height of the capitals
    pub cap: f32,
    pub pen: f32,
    /// room between letters, and how much wider they are drawn
    pub gap: f32,
    pub wide: f32,
    pub lean: f32,
    pub color: u32,
}
impl Pen<'_> {
    fn put(&mut self, lines: &[Vec<Point>], dots: &[Point], pen: f32, color: u32) {
        if let Some(c) = &mut self.to {
            let spots: Vec<Vec<Point>> = dots.iter().map(|d| vec![*d, *d]).collect();
            c.strokes(lines, pen, hex(color));
            c.strokes(&spots, pen * 1.35, hex(color));
        }
    }
    /// Text centred at a place. `^` raises what follows, ■ is an input box, and `~` makes the next letter slanted.
    pub fn text(&mut self, s: &str, x: f32, y: f32, st: Style) {
        // first how wide it is, then the drawing itself
        let w = self.run(s, 0.0, y, st, false);
        self.run(s, x - w / 2.0, y, st, true);
    }
    fn run(&mut self, s: &str, left: f32, y: f32, st: Style, draw: bool) -> f32 {
        let k = st.cap / 10.0;
        let (mut x, mut raised, mut slanted) = (left, false, false);
        for c in s.chars() {
            let (k, up) = if raised { (k * 0.62, st.cap * 0.36) } else { (k, 0.0) };
            let top = y - k * 5.0 - up;
            match c {
                '^' => raised = true,
                '~' => slanted = true,
                '■' => {
                    let d = 9.0 * st.cap / 11.8;
                    if let (true, Some(c)) = (draw, &mut self.to) {
                        let t = y - st.cap * 0.5 - d * 0.28;
                        c.shape(&[(x, t), (x + d, t), (x + d, t + d * 0.86), (x, t + d * 0.86)], hex(st.color));
                    }
                    x += d + 1.0;
                }
                _ if slanted => {
                    slanted = false;
                    let size = if raised { st.cap * 1.35 } else { st.cap * 2.1 };
                    if draw {
                        self.math.push(Math { c, at: (x, y + st.cap / 2.0 - if raised { st.cap * 0.52 } else { 0.0 }), size, color: st.color });
                    }
                    x += advance(c) * size + 0.12 * st.cap;
                }
                _ => {
                    let Some((w, path)) = letter(c) else { continue };
                    if draw {
                        let to = |a: f32, b: f32| (x + (a + (5.0 - b) * st.lean) * k * st.wide, top + b * k);
                        let (l, d) = trace(path, &to);
                        self.put(&l, &d, st.pen * if raised { 0.85 } else { 1.0 }, st.color);
                    }
                    x += w * k * st.wide + st.gap * k;
                }
            }
        }
        x - left - st.gap * k
    }
    /// A picture whose numbers are those of an enlarged photo: `from` is its corner and 1/2.9 its scale.
    /// `S` pen path, `B` filled box, `O` box, `T` height x y text, `F` filled shape, `C` raised comma
    fn picture(&mut self, s: &str, from: Point, pen: f32, color: u32) {
        let to = |x: f32, y: f32| (x / 2.9 + from.0, y / 2.9 + from.1);
        for s in s.split('|') {
            let (head, rest) = s.split_once(' ').unwrap();
            match head {
                "S" => {
                    let (l, d) = trace(rest, &to);
                    self.put(&l, &d, pen, color);
                }
                "T" => {
                    let v: Vec<&str> = rest.split_whitespace().collect();
                    let (x, y) = to(v[1].parse().unwrap(), v[2].parse().unwrap());
                    self.text(v[3], x, y, Style { cap: v[0].parse::<f32>().unwrap() / 2.9, pen, gap: 1.5, wide: 1.0, lean: 0.0, color });
                }
                _ => {
                    let Some(c) = &mut self.to else { continue };
                    let v = numbers(rest.split_whitespace().next().unwrap());
                    let corners = |v: &[f32]| { let ((a, b), (c, d)) = (to(v[0], v[1]), to(v[2], v[3])); vec![(a, b), (c, b), (c, d), (a, d)] };
                    match head {
                        "B" => c.shape(&corners(&v), hex(color)),
                        "O" => {
                            let mut b = corners(&v);
                            b.push(b[0]);
                            c.strokes(&[b], pen, hex(color));
                        }
                        "C" => {
                            let (x, y) = to(v[0], v[1]);
                            let r = v[2] / 2.9;
                            c.strokes(&[vec![(x, y), (x, y)]], 2.0 * r, hex(color));
                            c.shape(&[(x + r, y), (x + 0.8 * r, y + 1.5 * r), (x - 0.4 * r, y + 2.7 * r), (x - 0.75 * r, y + 2.3 * r), (x, y + r * 0.8)], hex(color));
                        }
                        _ => {
                            let p: Vec<Point> = rest.split_whitespace().map(|t| { let v = numbers(t); to(v[0], v[1]) }).collect();
                            c.shape(&p, hex(color));
                        }
                    }
                }
            }
        }
    }
}
const WHITE: u32 = 0xe4e4e4;
const GOLD: u32 = 0xdcae42;
const PINK: u32 = 0xee5f92;
const BLUE: u32 = 0x3fa2ea;
const PURPLE: u32 = 0x9a76ee;
const SILVER: u32 = 0xcfcfcf;
/// MODE and SETUP share the room above one key
fn side_by_side(s: &str) -> bool {
    matches!(s, "MODE" | "SETUP")
}
/// Corners of the enlarged photos of the upper and the lower small keys
const UPPER: Point = (440.0, 500.0);
const LOWER: Point = (440.0, 765.0);

/// Everything written on the case
#[rustfmt::skip]
pub fn write(p: &mut Pen) {
    let name = |cap, pen, wide| Style { cap, pen, gap: 2.9, wide, lean: 0.0, color: SILVER };
    p.text("EL-WAZIR", 547.0, 126.5, name(19.0, 4.2, 1.14));
    p.text("CALCULATOR", 547.0, 153.5, name(11.2, 2.2, 1.06));
    p.text("fx-991ES PLUS", 545.0, 182.0, name(14.6, 2.5, 0.98));
    p.text("NATURAL DISPLAY", 549.0, 207.0, Style { lean: 0.22, ..name(12.0, 2.4, 1.0) });
    p.text("2nd edition", 904.0, 232.0, name(12.8, 2.3, 0.92));

    // above the keys
    let small = |color| Style { cap: 11.8, pen: 1.55, gap: 2.7, wide: 0.92, lean: 0.0, color };
    for (x, s, c) in [(488.6, "SHIFT", GOLD), (570.3, "ALPHA", PINK), (818.0, "MODE", WHITE), (868.5, "SETUP", GOLD)] {
        p.text(s, x, 522.0, Style { cap: 12.6, gap: 2.4, wide: if side_by_side(s) { 0.78 } else { 0.88 }, ..small(c) });
    }
    p.text("ON", 928.5, 521.4, Style { cap: 12.6, gap: 3.4, ..small(WHITE) });
    for (x, y, s, c) in [
        (479.0, 634.5, "SOLVE", GOLD), (841.0, 633.0, "~x!", GOLD),
        (643.5, 709.0, "~x^3", GOLD), (680.6, 709.0, "DEC", BLUE), (769.3, 709.0, "HEX", BLUE), (817.5, 709.0, "10^■", GOLD), (860.7, 709.0, "BIN", BLUE), (903.6, 709.0, "~e^■", GOLD), (940.8, 709.0, "OCT", BLUE),
        (512.8, 784.8, "A", PINK), (561.0, 784.8, "FACT", GOLD), (599.7, 784.8, "B", PINK), (646.0, 784.8, "Abs", GOLD), (686.8, 784.8, "C", PINK), (733.2, 784.8, "sin^-1", GOLD), (773.6, 784.8, "D", PINK), (823.0, 784.8, "cos^-1", GOLD), (860.6, 784.8, "E", PINK), (910.6, 784.8, "tan^-1", GOLD), (947.8, 784.8, "F", PINK),
        (492.6, 859.0, "STO", GOLD), (601.0, 858.0, "~i", PURPLE), (664.4, 859.0, "%", GOLD), (776.5, 858.8, "X", PINK), (868.2, 858.8, "Y", PINK), (908.3, 858.8, "M−", GOLD), (951.0, 858.8, "M", PINK),
        (500.4, 944.6, "CONST", GOLD), (604.2, 944.6, "CONV", GOLD), (708.8, 944.6, "CLR", GOLD), (816.0, 944.6, "INS", GOLD), (918.4, 944.6, "OFF", GOLD),
        (499.8, 1036.4, "MATRIX", GOLD), (603.6, 1036.4, "VECTOR", GOLD), (813.6, 1036.4, "nPr", GOLD), (918.4, 1036.4, "nCr", GOLD),
        (499.2, 1127.4, "STAT", GOLD), (604.4, 1127.4, "CMPLX", GOLD), (709.2, 1127.4, "BASE", GOLD), (814.2, 1127.4, "Pol", GOLD), (918.2, 1127.4, "Rec", GOLD),
        (499.6, 1218.2, "Rnd", GOLD), (577.0, 1218.2, "Ran#", GOLD), (630.0, 1218.2, "RanInt", PINK), (688.6, 1218.2, "~π", GOLD), (734.4, 1218.2, "~e", PINK), (806.0, 1218.2, "DRG", GOLD),
    ] {
        // some names have less room than others
        let wide = match s { "VECTOR" => 0.8, "MATRIX" | "FACT" => 0.83, "RanInt" | "Ran#" => 0.9, "CONST" | "CONV" => 1.0, _ => 0.92 };
        p.text(s, x, y, Style { wide, ..small(c) });
    }
    for (s, from, c) in [
        ("S M203,379 L245,379 M203,399 L245,399", UPPER, PINK), ("B 453,364,463,374|B 453,387,463,397", UPPER, PINK),
        ("T 25 339 354 d|S M313,372 L362,372|T 25 322 392 d|T 21 344 390 x|B 378,360,407,382", UPPER, GOLD),
        ("O 1371,338,1401,349|S M1396,362 L1396,358 L1372,358 L1384,371 L1372,384 L1396,384 L1396,380|O 1371,393,1401,404|B 1409,361,1438,380", UPPER, GOLD),
        ("B 102,588,130,609|O 151,572,184,588|S M140,599 L193,599|O 151,610,184,626", UPPER, GOLD),
        ("T 22 379 584 3|S M369,607 L377,604 L388,625 L398,588 L433,588|B 410,604,433,627", UPPER, GOLD),
        ("B 807,576,828,596|S M821,604 L829,601 L840,620 L850,587 L880,587|O 857,599,879,618", UPPER, GOLD),
        ("S M111,41 L81,73 L117,73", LOWER, GOLD), ("S M330,273 L377,273|F 323,273 341,264 341,282", LOWER, GOLD), ("C 846,262,8.5", LOWER, GOLD),
        ("T 26 1067 270 a|T 25 1100 250 b|S M1083,272 L1117,272|T 25 1100 288 c|S M1140,260 L1127,271 L1140,283 M1151,260 L1164,271 L1151,283 M1133,267 L1158,267 M1133,276 L1158,276|T 25 1190 248 d|S M1174,272 L1207,272|T 25 1190 288 c", LOWER, GOLD),
    ] {
        p.picture(s, from, 1.45, c);
    }
    p.picture("F 1109,-3 1109,24 1135,10.5", (440.0, 1214.6), 1.4, GOLD);

    // on the small keys
    let main = |cap, wide| Style { cap, pen: 1.8, gap: 2.2, wide, lean: 0.0, color: WHITE };
    for (x, y, s, wide) in [
        (490.6, 669.5, "CALC", 0.9), (841.5, 669.0, "~x^-1", 1.0), (667.5, 744.0, "~x^2", 1.0), (839.0, 742.6, "log", 0.98), (926.0, 743.0, "ln", 0.98),
        (664.8, 818.6, "hyp", 0.98), (752.0, 817.8, "sin", 0.98), (839.2, 817.6, "cos", 0.92), (926.4, 817.8, "tan", 1.0),
        (493.0, 893.8, "RCL", 0.96), (577.8, 893.8, "ENG", 0.92), (664.6, 893.4, "(", 1.0), (752.4, 893.4, ")", 1.0), (925.4, 893.0, "M+", 0.98),
    ] {
        p.text(s, x, y, main(if s.len() == 1 { 21.0 } else { 18.6 }, wide));
    }
    p.text("~x", 749.0, 744.0, main(18.6, 1.0));
    for (s, from) in [
        ("S M331,521 L337,524 L343,521 L348,508 L358,472 L363,460 L369,456 L376,459|O 386,457,409,479|O 367,502,390,525|B 414,486,465,510", UPPER),
        ("T 50 1375 490 log|B 1427,493,1450,515|O 1458,462,1479,514", UPPER),
        ("B 122,668,173,694|S M108,706 L187,706|O 124,719,172,745", UPPER),
        ("S M361,708 L371,703 L383,733 L398,680 L440,680|B 409,704,442,735", UPPER),
        ("B 931,672,959,698", UPPER),
        ("T 60 97 158 (|S M124,158 L172,158|T 60 199 158 )", LOWER),
        ("S A343,157,13,14,0,360|C 384,150,10|C 430,150,10|C 463,150,10", LOWER),
        ("T 47 1092 371 S|S M1141,353 L1119,371 L1141,389 L1141,378 L1163,378 L1163,389 L1186,371 L1163,353 L1163,364 L1141,364 L1141,353|T 47 1218 371 D", LOWER),
    ] {
        p.picture(s, from, 1.75, WHITE);
    }
    // on the large keys
    let big = |cap, pen, wide| Style { cap, pen, gap: 2.1, wide, lean: 0.0, color: 0xf4f4f4 };
    for (i, s) in ["7", "8", "9", "4", "5", "6", "1", "2", "3", "0"].into_iter().enumerate() {
        let x = [499.4, 604.6, 709.2][i % 3] + if s == "7" { 2.0 } else if s == "1" { -2.0 } else { 0.0 };
        p.text(s, x, [989.6, 1081.0, 1172.0, 1262.6][i / 3], big(37.6, 3.4, 0.98));
    }
    p.text("DEL", 814.6, 989.6, big(26.0, 2.7, 0.98));
    p.text("AC", 917.6, 989.6, big(26.0, 2.7, 0.98));
    p.text("Ans", 814.2, 1262.6, big(24.6, 2.7, 1.0));
    p.text("×10^~x", 710.0, 1264.0, big(23.6, 2.5, 0.96));
    for s in ["S M1012,343 L1080,411 M1080,343 L1012,411", "S M1270,377 L1347,377", "S M1008,603 L1085,603 M1046.5,565 L1046.5,641", "S M1270,603 L1347,603", "S M1270,817 L1347,817 M1270,844 L1347,844"] {
        // these were measured in a photo with 2.5 points to a unit
        let (l, d) = trace(s.trim_start_matches("S "), &|x, y| (x / 2.5 + 395.0, y / 2.5 + 930.0));
        p.put(&l, &d, 3.1, 0xf4f4f4);
    }
    for (x, y, r) in [(918.6, 1069.6, 7.4), (918.6, 1091.2, 7.4), (604.6, 1262.6, 10.6)] {
        if let Some(c) = &mut p.to {
            c.strokes(&[vec![(x, y), (x, y)]], r, hex(0xf4f4f4));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_of_it_can_be_drawn() {
        let mut c = Canvas::new(630, 1312, 1.0, (394.0, 54.0), [0.0; 3]);
        let mut p = Pen { to: Some(&mut c), math: vec![] };
        write(&mut p);
        let math = p.math;
        assert_eq!(math.iter().map(|m| m.c).collect::<String>(), "xxeiπexxxx");
        assert!(c.px.iter().filter(|q| q[0] > 100.0).count() > 10_000);
        let mut q = Pen { to: None, math: vec![] };
        write(&mut q);
        assert_eq!(q.math, math);
    }
}
