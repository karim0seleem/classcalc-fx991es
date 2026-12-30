//! Reads lines "name|keys" and prints each screen: signs, dots without and with the cursor.
//! Used to compare with pictures of a real display.
use classcalc_es_core::{calc::Calc, keys, lcd};
use std::io::Read;

fn main() {
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).unwrap();
    let mut c = Calc::default();
    for l in s.lines().filter(|l| !l.is_empty()) {
        let (name, seq) = l.split_once('|').unwrap();
        for k in seq.split_whitespace().filter(|k| !k.starts_with('W')) {
            let (p, id) = k.split_once(':').unwrap_or(("", k));
            match p { "S" => c.press("shift"), "A" => c.press("alpha"), _ => {} }
            if id.bytes().all(|b| b.is_ascii_digit()) { id.chars().for_each(|d| c.press(&d.to_string())) } else { assert!(keys::key(id).is_some(), "{id}"); c.press(id) }
        }
        let l = lcd::show(&c);
        let bits = |v: Vec<bool>| v.into_iter().map(|b| if b { '1' } else { '0' }).collect::<String>();
        println!("{name}|{}|{}|{}", c.signs().join(" "), bits(l.dots(false)), bits(l.dots(true)));
    }
}
