//! The dot letters of the LCD, those of ClassCalc. The shapes are text pictures in the font folder,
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Large,
    Small,
}
impl Face {
    /// Every letter takes the same width
    pub fn advance(self) -> i32 {
        if self == Face::Large { 11 } else { 6 }
    }
    pub fn height(self) -> i32 {
        if self == Face::Large { 12 } else { 9 }
    }
    /// Row of the fraction bar and of the minus sign
    pub fn axis(self) -> i32 {
        if self == Face::Large { -5 } else { -4 }
    }
}
/// "@letter n" and then the rows; n is how far the last one is above the baseline
fn parse(file: &str) -> HashMap<char, Pic> {
    let mut out = HashMap::new();
    let mut lines = file.lines().peekable();
    while let Some(l) = lines.next() {
        let Some((name, n)) = l.strip_prefix('@').and_then(|h| h.rsplit_once(' ')) else { continue };
        let (Some(c), Ok(n)) = (name.chars().next(), n.parse::<i32>()) else { continue };
        let mut rows = vec![];
        while let Some(r) = lines.next_if(|l| !l.starts_with('@')) {
            rows.push(r);
        }
        let top = 1 - n - rows.len() as i32;
        let mut p = Pic { w: rows.first().map_or(0, |r| r.len()) as i32, up: 1 - top, down: (-n).max(0), ..Pic::default() };
        for (y, r) in rows.iter().enumerate() {
            p.dots.extend(r.bytes().enumerate().filter(|b| b.1 == b'#').map(|b| (b.0 as i32, top + y as i32)));
        }
        out.insert(c, p);
    }
    out
}
pub fn glyph(face: Face, c: char) -> Option<&'static Pic> {
    static ALL: OnceLock<[HashMap<char, Pic>; 2]> = OnceLock::new();
    ALL.get_or_init(|| [parse(include_str!("../font/large.txt")), parse(include_str!("../font/small.txt"))])[face as usize].get(&c)
}
/// The letter to draw for one of the calculator's own signs, and whether it stands low (-1) or high (1)
fn sign(c: char, first: bool) -> (char, i32) {
    // names of constants: what follows the first letter stands low
    const NAMES: &str = "mpneμhμNBħαrλcγpnR∞uFNAkV012σεΦgGZta";
    if let Some(l) = (c as u32).checked_sub(0xe100).and_then(|i| NAMES.chars().nth(i as usize)) {
        return (if l == 'm' { '𝐦' } else { l }, if first { 0 } else { -1 });
    }
    match c {
        'Ⓜ' | 'Ⓧ' => ('\u{e002}', 0),
        'Ⓝ' => ('\u{e003}', 0),
        'Ⓨ' => ('\u{e004}', 0),
        'Ⓩ' => ('\u{e005}', 0),
        'ⓧ' | '𝑥' => ('x', 0),
        'ⓨ' | '𝑦' => ('y', 0),
        '𝑑' => ('d', 0),
        'ᴀ' => ('A', 0),
        'ʙ' => ('B', 0),
        'ᴄ' => ('C', 0),
        'ℓ' => ('L', 0),
        '⌟' => ('┘', 0),
        'º' => ('°', 0),
        '⓾' | '⓫' => ('⏨', 0),
        'ₙ' => ('n', -1),
        'ˣ' => ('x', 1),
        // one sign for the power of −1
        c => (c, 0),
    }
}
pub fn write(s: &str, face: Face) -> Pic {
    let big = face == Face::Large;
    // the small letters have no single sign for the power of −1
    let s = &if big { s.to_string() } else { s.replace('⁻', "\u{207b}¹") };
    let mut p = Pic { up: face.height(), ..Pic::default() };
    let atm = s == "\u{e123}\u{e122}\u{e100}";
    let mut before = ' ';
    for ch in s.chars() {
        let (c, level) = if ch == '⁻' { if big { ('\u{e001}', 0) } else { ('-', 1) } } else { sign(ch, atm || !('\u{e100}'..='\u{e1ff}').contains(&before)) };
        before = ch;
        let (f, y) = match level { 0 => (face, 0), 1 => (Face::Small, if big { -6 } else { -3 }), _ => (Face::Small, if big { 3 } else { 1 }) };
        let step = match c { '⏨' if f == Face::Large => 22, '⏨' => 12, _ => f.advance() };
        let x = p.w;
        match c {
            ' ' => {}
            '_' => p.fill(x + 1..x + step - 1, 0..1 + big as i32),
            'Π' => {
                p.fill(x..x + 11, -11..-9);
                p.fill(x + 2..x + 4, -9..1);
                p.fill(x + 7..x + 9, -9..1);
            }
            '▷' => {
                for d in 0..8i32 {
                    let n = 2 * (1 + d.min(7 - d));
                    p.fill(x..x + 1, d - 9..d - 8);
                    p.fill(x + n - 2..x + n, d - 9..d - 8);
                }
            }
            c => {
                let g = glyph(f, c);
                assert!(g.is_some() || !cfg!(test), "no {f:?} dots for {c:?} in {s:?}");
                if let Some(g) = g {
                    p.add(g, x + ((step - g.w) / 2).max(0), y);
                }
            }
        }
        p.w = x + step;
    }
    p
}
