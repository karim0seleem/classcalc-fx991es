//! Whole key sequences, checked by what the display says at the end.
use crate::calc::*;
use crate::keys::{self, KEYS};
use crate::lcd;
use crate::num::Err;

/// "2 plus 3 eq": keys in order, S: and A: for SHIFT and ALPHA before a key, numbers as one word
fn after(c: &mut Calc, seq: &str) {
    for k in seq.split_whitespace() {
        let (p, id) = k.split_once(':').unwrap_or(("", k));
        match p { "S" => c.press("shift"), "A" => c.press("alpha"), _ => {} }
        if id.bytes().all(|b| b.is_ascii_digit()) {
            id.chars().for_each(|d| c.press(&d.to_string()));
        } else {
            assert!(keys::key(id).is_some(), "{id}");
            c.press(id);
        }
        lcd::show(c);
    }
}
fn result(c: &Calc) -> String {
    match &c.scr {
        Scr::Error(e) => format!("{e:?}"),
        Scr::Answers(l, i, v) => crate::display::value(&l[*i].1, &c.shown_set(), *v, c.set.polar).plain(),
        Scr::Solved(x, ..) => format!("{x}"),
        _ => c.result.as_ref().map_or(String::new(), |s| lcd::result(c, s).plain()),
    }
}
fn run(seq: &str) -> String {
    let mut c = Calc::default();
    after(&mut c, seq);
    result(&c)
}
#[test]
fn arithmetic() {
    for (keys, want) in [
        ("2 plus 3 times 4 eq", "14"), ("1 frac 2 right plus 1 frac 3 eq", "5/6"), ("sqrt 8 eq", "2√2"), ("sin 60 rparen eq", "√3/2"),
        ("S:exp eq", "π"), ("neg 3 square eq", "-9"), ("lparen neg 3 rparen square eq", "9"), ("5 S:inv eq", "120"), ("10 S:divide 3 eq", "120"), ("5 S:times 2 eq", "20"),
        ("17 A:frac 5 eq", "3,R=2"), ("A:times 28 S:rparen 35 eq", "7"), ("A:divide 9 S:rparen 15 eq", "45"), ("1 divide 0 eq", "Math"),
        ("integral A:rparen square right 0 up 3 eq", "9"), ("S:logk A:rparen right 1 right 10 eq", "55"), ("A:logk A:rparen right 1 right 5 eq", "120"), ("logk 2 right 8 eq", "3"),
        ("5 S:rcl neg A:neg plus 1 eq", "6"), ("7 eq times 2 eq", "14"), ("S:hyp neg 4 eq", "4"), ("ln A:exp rparen eq", "1"),
    ] {
        assert_eq!(run(keys), want, "{keys}");
    }
}
#[test]
fn the_ways_to_show_a_result() {
    assert_eq!(run("7 frac 4 eq sd"), "1.75");
    assert_eq!(run("360 S:eng S:dms"), "");
    let mut c = Calc::default();
    after(&mut c, "360 eq S:dms");
    assert!(result(&c).contains('2') && result(&c).contains('5'), "{}", result(&c));
    after(&mut c, "ac 1 frac 3 eq sd sd");
    assert_eq!(result(&c), "0.3333333333");
}
#[test]
fn equations() {
    let mut c = Calc::default();
    after(&mut c, "mode 5 1 1 eq 1 eq 5 eq 1 eq neg 1 eq 1 eq eq");
    assert_eq!(result(&c), "3");
    after(&mut c, "eq");
    assert_eq!(result(&c), "2");
    after(&mut c, "mode 5 3 1 eq neg 5 eq 6 eq eq");
    assert_eq!(result(&c), "3");
    after(&mut c, "mode 5 4 1 eq neg 6 eq 11 eq neg 6 eq eq");
    let mut roots = vec![result(&c)];
    for _ in 0..2 {
        after(&mut c, "eq");
        roots.push(result(&c));
    }
    roots.sort();
    assert_eq!(roots, ["1", "2", "3"]);
}
#[test]
fn solve_and_calc() {
    assert_eq!(run("A:rparen square A:calc 9 S:calc 2 eq"), "3");
    assert_eq!(run("2 A:rparen plus 1 calc 5 eq"), "11");
}
/// SOLVE from one end to the other, as on the real calculator
#[test]
fn solve_as_the_original_does() {
    let solved = |c: &Calc| match c.scr { Scr::Solved(x, d, done) => (x, d, done), ref s => panic!("{s:?}") };
    let near = |c: &Calc, x: f64| { let s = solved(c); assert!((s.0 - x).abs() < 1e-11 && s.1 == 0.0 && s.2, "{s:?}, not {x}"); };
    let mut c = Calc::default();
    after(&mut c, "5 A:rparen square A:calc 25 S:calc 555 eq");
    near(&c, 5f64.sqrt());
    // once more from the answer, for the other root
    after(&mut c, "S:calc neg 555 eq");
    near(&c, -(5f64.sqrt()));
    // the arrows go back to the equation, which can be changed
    after(&mut c, "left");
    assert_eq!((&c.scr, c.ed.i, c.ed.idle), (&Scr::Calc, 6, false));
    after(&mut c, "del del 80 S:calc 1 eq");
    near(&c, 4.0);
    after(&mut c, "right");
    assert_eq!((c.ed.i, c.ed.idle), (0, false));
    // AC leaves the question at once, and an arrow brings the equation back
    after(&mut c, "S:calc 7 ac");
    assert!(c.ed.is_empty() && c.scr == Scr::Calc);
    after(&mut c, "left");
    assert_eq!(c.ed.i, 6);
    for (keys, x) in [("A:rparen square minus 2 A:rparen plus 1 A:calc 0 S:calc 5 eq", 1.0), ("sin A:rparen rparen A:calc 0 dot 5 S:calc 200 eq", 150.0), ("1 divide 3 A:rparen A:calc 2 S:calc 1 eq", 1.0 / 6.0)] {
        c = Calc::default();
        after(&mut c, keys);
        near(&c, x);
    }
    c = Calc::default();
    after(&mut c, "1 divide A:rparen A:calc 0 S:calc 1 eq");
    assert!(!solved(&c).2);
    for (keys, e) in [("3 S:calc", Err::Variable), ("2 plus A:calc A:rparen S:calc 1 eq", Err::Syntax), ("A:rparen square plus 1 S:calc 1 eq", Err::CantSolve)] {
        c = Calc::default();
        after(&mut c, keys);
        assert_eq!(c.scr, Scr::Error(e), "{keys}");
    }
}
#[test]
fn other_modes() {
    assert_eq!(run("mode 2 lparen 1 plus eng rparen square eq"), "2ⅈ");
    let mut c = Calc::default();
    after(&mut c, "mode 4 255 eq");
    assert!(matches!(&c.result, Some(Shown { out: Out::Base(255), .. })));
    after(&mut c, "mode 3 1 2 eq 4 eq 6 eq ac S:1 4 2 eq");
    assert_eq!(result(&c), "4");
    after(&mut c, "mode 6 1 5 1 eq 2 eq 3 eq 4 eq ac S:4 7 S:4 3 rparen eq");
    assert_eq!(result(&c), "-2");
    after(&mut c, "mode 7 A:rparen square eq eq 1 eq 3 eq 1 eq");
    assert_eq!(c.scr, Scr::Grid(List::Table, 0, 0));
    assert_eq!(c.cell(List::Table, 2, 1).unwrap().unwrap().v, 9.0);
}
/// Whatever is pressed, there is something to draw
#[test]
fn no_key_sequence_breaks_it() {
    let mut seed = 7u64;
    for _ in 0..60 {
        let mut c = Calc::default();
        let mut done = String::new();
        for _ in 0..120 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let k = &KEYS[(seed >> 33) as usize % KEYS.len()];
            done += k.id;
            done.push(' ');
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { c.press(k.id); lcd::show(&c).dots(true).len() }));
            assert!(r.is_ok(), "{done}");
        }
    }
}
#[test]
fn everything_can_be_written() {
    use crate::{data, display::token, font::{write, Face}};
    for (name, _) in data::CONSTANTS {
        write(name, Face::Large);
        write(name, Face::Small);
    }
    for n in 1..=40 {
        write(&token(&format!("conv:{n}")), Face::Large);
    }
    let mut c = Calc::default();
    for (kind, id) in (0..8).flat_map(|k| ["base", "clr", "cmplx", "dim0", "dim1", "dim2", "dist", "distr", "drg", "eqn", "fix", "hyp", "ineq", "ineq2", "ineq3", "len0", "len1", "len2", "matdata", "matdim", "matrix", "minmax", "mode", "mthio", "newtype", "norm", "reg", "sci", "setcmplx", "setdisp", "setrdec", "setstat", "settable", "setup", "stat", "statedit", "statrow", "stattype", "sum", "var", "vctdata", "vctdim", "vector", "verify", "way3", "way4", "way5"].map(|i| (k, i))) {
        c.stat_kind = kind;
        let m = c.menu(id);
        for page in &m.pages {
            for (name, action) in page {
                // a number, a colon and the name fit in their part of the line
                let w = write(&format!("1:{name}"), Face::Large).w;
                assert!(w <= if m.columns == 2 { lcd::W / 2 } else { lcd::W }, "{id} {name} {w}");
                if ["stat:", "est:"].iter().any(|p| action.starts_with(p)) {
                    write(&token(action), Face::Large);
                }
            }
        }
    }
}
