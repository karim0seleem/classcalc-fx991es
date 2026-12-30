//! Draws the case into a picture: smooth outlines, soft shadows and shading. Lengths are in units of the window.
pub type Rgb = [f32; 3];
pub const fn hex(c: u32) -> Rgb {
    [(c >> 16 & 255) as f32, (c >> 8 & 255) as f32, (c & 255) as f32]
}
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}
/// 0 before `a`, 1 after `b`, smooth between them
pub fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// The value at `x` of a line through points in order of x
pub fn along(v: &[(f32, f32)], x: f32) -> f32 {
    match v.iter().position(|p| p.0 > x) {
        None => v[v.len() - 1].1,
        Some(0) => v[0].1,
        Some(i) => v[i - 1].1 + (v[i].1 - v[i - 1].1) * (x - v[i - 1].0) / (v[i].0 - v[i - 1].0),
    }
}
pub type Point = (f32, f32);
/// A smooth curve through points; it passes sharp corners where two points are close together
pub fn smooth(v: &[Point], closed: bool) -> Vec<Point> {
    let n = v.len() as isize;
    let at = |i: isize| v[if closed { i.rem_euclid(n) } else { i.clamp(0, n - 1) } as usize];
    let mut out = vec![];
    for i in 0..if closed { n } else { n - 1 } {
        let (p, a, b, q) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        let gap = |a: Point, b: Point| (a.0 - b.0).hypot(a.1 - b.1).max(1e-3);
        let len = gap(a, b);
        // the slope at a point follows its neighbours, but no further than the nearer one
        let slope = |l: Point, m: Point, r: Point| {
            let (x, y) = (gap(l, m), gap(m, r));
            let f = |l: f32, m: f32, r: f32| ((m - l) / x * y + (r - m) / y * x) / (x + y) * len;
            (f(l.0, m.0, r.0), f(l.1, m.1, r.1))
        };
        let s = if !closed && i == 0 { (b.0 - a.0, b.1 - a.1) } else { slope(p, a, b) };
        let e = if !closed && i == n - 2 { (b.0 - a.0, b.1 - a.1) } else { slope(a, b, q) };
        for j in 0..10 {
            let t = j as f32 / 10.0;
            let (t2, t3) = (t * t, t * t * t);
            let f = |a: f32, b: f32, s: f32, e: f32| a * (2.0 * t3 - 3.0 * t2 + 1.0) + s * (t3 - 2.0 * t2 + t) + b * (3.0 * t2 - 2.0 * t3) + e * (t3 - t2);
            out.push((f(a.0, b.0, s.0, e.0), f(a.1, b.1, s.1, e.1)));
        }
    }
    if !closed {
        out.push(v[v.len() - 1]);
    }
    out
}
/// How much of each picture point a shape covers
#[derive(Clone)]
pub struct Mask {
    x: i32,
    y: i32,
    w: usize,
    h: usize,
    a: Vec<f32>,
}
impl Mask {
    fn get(&self, x: i32, y: i32) -> f32 {
        let (x, y) = (x - self.x, y - self.y);
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 { 0.0 } else { self.a[y as usize * self.w + x as usize] }
    }
    fn blur(&self, r: f32) -> Mask {
        let k = r.round().max(1.0) as usize;
        let pad = 3 * k;
        let mut m = Mask { x: self.x - pad as i32, y: self.y - pad as i32, w: self.w + 2 * pad, h: self.h + 2 * pad, a: vec![] };
        m.a = (0..m.h).flat_map(|y| (0..m.w).map(move |x| (x, y))).map(|(x, y)| self.get(x as i32 + m.x, y as i32 + m.y)).collect();
        for _ in 0..2 {
            for (lines, len, next, start) in [(m.h, m.w, 1, m.w), (m.w, m.h, m.w, 1)] {
                let mut line = vec![0.0f32; len];
                for l in 0..lines {
                    let base = l * start;
                    let mut sum = 0.0;
                    for (i, v) in line.iter_mut().enumerate() {
                        *v = m.a[base + i * next];
                    }
                    for v in line.iter().take(k) {
                        sum += v;
                    }
                    for i in 0..len {
                        sum += line.get(i + k).unwrap_or(&0.0) - if i > k { line[i - k - 1] } else { 0.0 };
                        m.a[base + i * next] = sum / (2 * k + 1) as f32;
                    }
                }
            }
        }
        m
    }
}
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    /// picture points in a unit
    pub u: f32,
    /// the place of its top left corner
    pub from: Point,
    pub px: Vec<Rgb>,
}
impl Canvas {
    pub fn new(w: usize, h: usize, u: f32, from: Point, c: Rgb) -> Self {
        Canvas { w, h, u, from, px: vec![c; w * h] }
    }
    pub fn mask(&self, v: &[Point]) -> Mask {
        const SUB: usize = 4;
        let v: Vec<Point> = v.iter().map(|p| ((p.0 - self.from.0) * self.u, (p.1 - self.from.1) * self.u)).collect();
        let bound = |f: fn(&Point) -> f32| v.iter().map(f).fold((f32::MAX, f32::MIN), |b, x| (b.0.min(x), b.1.max(x)));
        let ((x0, x1), (y0, y1)) = (bound(|p| p.0), bound(|p| p.1));
        let (x, y) = (x0.floor() as i32, y0.floor() as i32);
        let (w, h) = ((x1.ceil() as i32 - x + 1) as usize, (y1.ceil() as i32 - y + 1) as usize);
        let mut a = vec![0.0; w * h];
        for s in 0..h * SUB {
            let line = y as f32 + (s as f32 + 0.5) / SUB as f32;
            let mut cuts: Vec<f32> = (0..v.len()).filter_map(|i| {
                let (p, q) = (v[i], v[(i + 1) % v.len()]);
                ((p.1 <= line) != (q.1 <= line)).then(|| p.0 + (line - p.1) / (q.1 - p.1) * (q.0 - p.0) - x as f32)
            }).collect();
            cuts.sort_by(f32::total_cmp);
            for c in cuts.chunks_exact(2) {
                for i in c[0].max(0.0) as usize..=(c[1].max(0.0) as usize).min(w - 1) {
                    a[s / SUB * w + i] += (c[1].min(i as f32 + 1.0) - c[0].max(i as f32)).max(0.0) / SUB as f32;
                }
            }
        }
        Mask { x, y, w, h, a }
    }
    /// Colour the masked part; `c` gives colour and strength at a place, in units
    pub fn fill(&mut self, m: &Mask, c: impl Fn(f32, f32) -> (Rgb, f32)) {
        for y in m.y.max(0)..(m.y + m.h as i32).min(self.h as i32) {
            for x in m.x.max(0)..(m.x + m.w as i32).min(self.w as i32) {
                let a = m.get(x, y);
                if a > 0.0 {
                    let (rgb, k) = c((x as f32 + 0.5) / self.u + self.from.0, (y as f32 + 0.5) / self.u + self.from.1);
                    let p = &mut self.px[y as usize * self.w + x as usize];
                    *p = mix(*p, rgb, a * k);
                }
            }
        }
    }
    pub fn shape(&mut self, v: &[Point], c: Rgb) {
        let m = self.mask(v);
        self.fill(&m, |_, _| (c, 1.0));
    }
    pub fn shadow(&mut self, m: &Mask, dx: f32, dy: f32, soft: f32, k: f32) {
        let mut s = m.blur(soft * self.u);
        s.x += (dx * self.u).round() as i32;
        s.y += (dy * self.u).round() as i32;
        self.fill(&s, |_, _| ([0.0; 3], k));
    }
    /// Along the edge on the side that (dx, dy) comes from, inside the shape
    pub fn rim(&mut self, m: &Mask, dx: f32, dy: f32, soft: f32, c: Rgb, k: f32) {
        let far = if soft > 0.0 { m.blur(soft * self.u) } else { m.clone() };
        let (sx, sy) = ((dx * self.u).round() as i32, (dy * self.u).round() as i32);
        let mut e = m.clone();
        for y in 0..m.h as i32 {
            for x in 0..m.w as i32 {
                e.a[y as usize * m.w + x as usize] *= 1.0 - far.get(x + m.x - sx, y + m.y - sy);
            }
        }
        self.fill(&e, |_, _| (c, k));
    }
}
impl Canvas {
    /// Lines drawn with a round pen
    pub fn strokes(&mut self, lines: &[Vec<Point>], width: f32, c: Rgb) {
        let p = |q: &Point| ((q.0 - self.from.0) * self.u, (q.1 - self.from.1) * self.u);
        let half = width * self.u / 2.0;
        let all: Vec<Point> = lines.iter().flatten().map(p).collect();
        if all.is_empty() {
            return;
        }
        let bound = |f: fn(&Point) -> f32| all.iter().map(f).fold((f32::MAX, f32::MIN), |b, x| (b.0.min(x), b.1.max(x)));
        let ((x0, x1), (y0, y1)) = (bound(|p| p.0), bound(|p| p.1));
        let (x, y) = ((x0 - half - 1.0).floor() as i32, (y0 - half - 1.0).floor() as i32);
        let (w, h) = (((x1 + half + 2.0).ceil() as i32 - x) as usize, ((y1 + half + 2.0).ceil() as i32 - y) as usize);
        let mut m = Mask { x, y, w, h, a: vec![0.0; w * h] };
        for l in lines {
            for s in l.windows(2) {
                let (a, b) = (p(&s[0]), p(&s[1]));
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let len = (dx * dx + dy * dy).max(1e-9);
                let span = |a: f32, b: f32, o: i32, n: usize| ((a.min(b) - half - 1.0 - o as f32).max(0.0) as usize)..(((a.max(b) + half + 2.0 - o as f32).max(0.0) as usize).min(n));
                for j in span(a.1, b.1, y, h) {
                    for i in span(a.0, b.0, x, w) {
                        let (px, py) = (x as f32 + i as f32 + 0.5 - a.0, y as f32 + j as f32 + 0.5 - a.1);
                        let t = ((px * dx + py * dy) / len).clamp(0.0, 1.0);
                        let d = (px - t * dx).hypot(py - t * dy);
                        let v = (half - d + 0.5).clamp(0.0, 1.0).min(2.0 * half);
                        let o = &mut m.a[j * w + i];
                        *o = o.max(v);
                    }
                }
            }
        }
        self.fill(&m, |_, _| (c, 1.0));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_shape_covers_its_area() {
        let c = Canvas::new(40, 40, 2.0, (0.0, 0.0), [0.0; 3]);
        let m = c.mask(&[(2.25, 3.0), (10.25, 3.0), (10.25, 8.0), (2.25, 8.0)]);
        assert!((m.a.iter().sum::<f32>() - 160.0).abs() < 0.5);
        assert!((m.blur(3.0).a.iter().sum::<f32>() - 160.0).abs() < 1.0);
    }
    #[test]
    fn curves_pass_through_their_points() {
        let v = [(0.0, 0.0), (5.0, 1.0), (6.0, 9.0), (1.0, 7.0)];
        for closed in [false, true] {
            let s = smooth(&v, closed);
            assert!(v.iter().all(|p| s.iter().any(|q| (p.0 - q.0).hypot(p.1 - q.1) < 0.01)));
        }
    }
}
