//! Smooth writing for the display: the dots of a letter are joined by a round pen one dot wide,
//! so that letters look written instead of built from squares.
use crate::lcd::{Lcd, H, W};

/// A curve from the first point to the last one, bent towards the middle one. Lengths are in dots.
pub type Curve = [(f32, f32); 3];

/// What to draw: the dark curves, then the dark cell of a table (left, top, right, bottom) and the light curves on it
pub struct Ink {
    pub dark: Vec<Curve>,
    pub cell: Option<[f32; 4]>,
    pub light: Vec<Curve>,
}
pub fn ink(l: &Lcd) -> Ink {
    let Some([x0, y0, x1, y1]) = l.cell else { return Ink { dark: curves(&l.on), cell: None, light: vec![] } };
    let part = |inside: bool| -> Vec<bool> {
        l.on.iter().enumerate().map(|(i, on)| {
            let (x, y) = (i as i32 % W, i as i32 / W);
            ((x0..x1).contains(&x) && (y0..y1).contains(&y)) == inside && *on != inside
        }).collect()
    };
    // a little wider than the dots, so that the digits do not touch its edge
    let cell = Some([x0 as f32, y0 as f32, x1 as f32 + 0.5, y1 as f32 + 0.5]);
    Ink { dark: curves(&part(false)), cell, light: curves(&part(true)) }
}
pub fn curves(on: &[bool]) -> Vec<Curve> {
    let lit = |x: i32, y: i32| (0..W).contains(&x) && (0..H).contains(&y) && on[(y * W + x) as usize];
    let solid = |x: i32, y: i32| [(0, 0), (-1, 0), (0, -1), (-1, -1)].into_iter().any(|(a, b)| lit(x + a, y + b) && lit(x + a + 1, y + b) && lit(x + a, y + b + 1) && lit(x + a + 1, y + b + 1));
    // neighbours that a dot is joined to; across a corner only where nothing lies beside it,
    // or on the slope of something solid
    let joined = |x: i32, y: i32| -> Vec<(i32, i32)> {
        [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)].into_iter()
            .filter(|&(dx, dy)| lit(x + dx, y + dy) && (dx == 0 || dy == 0 || !lit(x + dx, y) && !lit(x, y + dy) || lit(x + dx, y) != lit(x, y + dy) && (solid(x + dx, y) || solid(x, y + dy)))).collect()
    };
    // a real corner has two straight arms, as in a box or in an L
    let bend = |x: i32, y: i32| -> Option<[(i32, i32); 2]> {
        let n = joined(x, y);
        let &[a, b] = &n[..] else { return None };
        let square = a.0 * b.0 + a.1 * b.1 == 0 && a.0 * a.1 == 0 && b.0 * b.1 == 0;
        let arm = |d: (i32, i32)| lit(x + 2 * d.0, y + 2 * d.1);
        (!(square && arm(a) && arm(b))).then_some([a, b])
    };
    // where the line goes through a dot: a little inside of a bend
    let place = |x: i32, y: i32| -> (f32, f32) {
        let (mut p, q) = ((x as f32 + 0.5, y as f32 + 0.5), bend(x, y));
        if let Some([a, b]) = q {
            p.0 += (a.0 + b.0) as f32 * 0.2;
            p.1 += (a.1 + b.1) as f32 * 0.2;
        }
        p
    };
    let half = |a: (f32, f32), b: (f32, f32)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let mut out = vec![];
    for (x, y) in (0..H).flat_map(|y| (0..W).map(move |x| (x, y))).filter(|p| lit(p.0, p.1)) {
        let p = place(x, y);
        let to = |d: (i32, i32)| half(p, place(x + d.0, y + d.1));
        if let Some([a, b]) = bend(x, y) {
            out.push([to(a), p, to(b)]);
            continue;
        }
        let n = joined(x, y);
        if n.is_empty() {
            out.push([p; 3]);
        }
        out.extend(n.into_iter().map(|d| [p, half(p, to(d)), to(d)]));
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    fn screen(rows: &[&str]) -> Vec<bool> {
        let mut v = vec![false; (W * H) as usize];
        for (y, r) in rows.iter().enumerate() {
            for (x, _) in r.bytes().enumerate().filter(|b| b.1 == b'#') {
                v[y * W as usize + x] = true;
            }
        }
        v
    }
    #[test]
    fn lines_stay_straight_and_boxes_keep_their_corners() {
        let flat = curves(&screen(&["#####"]));
        assert!(flat.iter().flatten().all(|p| p.1 == 0.5));
        let b = curves(&screen(&["#####", "#...#", "#...#", "#...#", "#####"]));
        assert!(b.iter().flatten().any(|p| *p == (0.5, 0.5)));
        assert!(b.iter().flatten().all(|p| [0.5, 4.5].contains(&p.0) || [0.5, 4.5].contains(&p.1)));
    }
    #[test]
    fn a_ring_is_round_and_a_point_is_a_point() {
        let r = curves(&screen(&[".###.", "#...#", "#...#", ".###."]));
        // every curve goes on where another ends
        for c in &r {
            assert!(r.iter().filter(|d| d[0] == c[2] || d[2] == c[2]).count() >= 2, "{c:?}");
        }
        assert_eq!(curves(&screen(&["#"])), vec![[(0.5, 0.5); 3]]);
    }
}
