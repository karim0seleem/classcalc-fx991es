//! The dot letters of the LCD. The shapes are text pictures in font/lcd.txt,
//! so they can be read and changed with any editor.
use std::collections::HashMap;
use std::sync::OnceLock;

/// A picture made of dots. Row 0 is the baseline; rows above it are negative.
#[derive(Clone, Default, Debug)]
pub struct Pic {
    pub w: i32,
    /// rows from the top down to the baseline, which is included
    pub up: i32,
    pub down: i32,
    /// empty columns at the end, before which the cursor stands
    pub slack: i32,
    /// columns by which a closing bracket moves nearer
    pub tuck: i32,
    pub dots: Vec<(i32, i32)>,
    /// column, top row, bottom row, underline
    pub cursor: Option<(i32, i32, i32, bool)>,
}
impl Pic {
    /// Draw another picture into this one, with its baseline start at (x, y)
    pub fn add(&mut self, o: &Pic, x: i32, y: i32) {
        self.w = self.w.max(x + o.w);
        self.up = self.up.max(o.up - y);
        self.down = self.down.max(o.down + y);
        self.dots.extend(o.dots.iter().map(|d| (d.0 + x, d.1 + y)));
        self.cursor = self.cursor.or(o.cursor.map(|c| (c.0 + x, c.1 + y, c.2 + y, c.3)));
    }
    pub fn fill(&mut self, x: std::ops::Range<i32>, y: std::ops::Range<i32>) {
        self.up = self.up.max(1 - y.start);
        self.down = self.down.max(y.end - 1);
        self.dots.extend(y.flat_map(|y| x.clone().map(move |x| (x, y))));
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Face {
    Large,
    Small,
    Tiny,
}
impl Face {
    pub fn height(self) -> i32 {
        match self { Face::Large => 9, Face::Small => 6, Face::Tiny => 5 }
    }
    /// Row of the fraction bar and of the minus sign
    pub fn axis(self) -> i32 {
        match self { Face::Large => -4, _ => -2 }
    }
}
type Shapes = HashMap<(Face, char), Pic>;
fn shapes() -> &'static Shapes {
    static ALL: OnceLock<Shapes> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut out = Shapes::new();
        let mut lines = include_str!("../font/lcd.txt").lines().skip(1).peekable();
        while let Some(head) = lines.next() {
            let mut h = head.chars().skip(1);
            let face = match h.next() { Some('L') => Face::Large, Some('S') => Face::Small, _ => Face::Tiny };
            let Some(c) = h.next() else { continue };
            let mut p = Pic { up: face.height(), ..Pic::default() };
            let mut y = 1 - face.height();
            while let Some(r) = lines.next_if(|l| !l.starts_with('@')) {
                p.w = p.w.max(r.len() as i32);
                p.dots.extend(r.bytes().enumerate().filter(|b| b.1 == b'#').map(|b| (b.0 as i32, y)));
                y += 1;
            }
            // the smallest letters are written with one empty column after them
            p.w += (face == Face::Tiny) as i32;
            out.insert((face, c), p);
        }
        // small letters that are never seen alone are made from the large ones
        let missing: Vec<char> = out.keys().filter(|k| k.0 == Face::Large && !out.contains_key(&(Face::Small, k.1))).map(|k| k.1).collect();
        for c in missing {
            let l = &out[&(Face::Large, c)];
            let rows = [-8, -7, -5, -3, -1, 0];
            let dots = l.dots.iter().filter_map(|d| rows.iter().position(|r| *r == d.1).map(|i| (d.0, i as i32 - 5))).collect();
            let p = Pic { w: l.w, up: 6, dots, ..Pic::default() };
            out.insert((Face::Small, c), p);
        }
        out
    })
}
pub fn glyph(face: Face, c: char) -> Option<&'static Pic> {
    shapes().get(&(face, c))
}
pub fn write(s: &str, face: Face) -> Pic {
    let mut p = Pic { up: face.height(), ..Pic::default() };
    for c in s.chars() {
        let x = p.w;
        match glyph(face, c) {
            Some(g) => p.add(g, x, 0),
            None => p.w += if face == Face::Tiny { 4 } else { 6 },
        }
    }
    p
}
