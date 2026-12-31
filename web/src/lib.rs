//! The calculator for a web page: a few plain functions over the engine, called by react/engine.js.
//! One instance of the module is one calculator. Everything is passed through `BUF`.
use classcalc_es_core::{calc::Calc, display::Settings, engine, ink, keys::KEYS, lcd};
use std::cell::RefCell;

/// In the order of the picture signs.webp, which is that of `SIGNS` in app/src/skin.rs
const SIGNS: [&str; 18] = ["S", "A", "M", "STO", "RCL", "STAT", "CMPLX", "MAT", "VCT", "D", "R", "G", "FIX", "SCI", "Math", "▼", "▲", "Disp"];

struct State {
    calc: Calc,
    buf: [u8; 256],
    lines: Vec<f32>,
}
thread_local!(static STATE: RefCell<State> = RefCell::new(State { calc: Calc::default(), buf: [0; 256], lines: vec![] }));
fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

/// Where the settings are read and written
#[no_mangle]
pub extern "C" fn buffer() -> *mut u8 {
    with(|s| s.buf.as_mut_ptr())
}
#[no_mangle]
pub extern "C" fn seed(a: u32, b: u32) {
    engine::seed((a as u64) << 32 | b as u64);
}
/// Press the key with this number in `KEYS`
#[no_mangle]
pub extern "C" fn press(key: usize) {
    if let Some(k) = KEYS.get(key) {
        with(|s| s.calc.press(k.id));
    }
}
/// Prepare the display and give the place of its numbers: how many dark curves and how many light ones,
/// the cursor and the dark cell (left, top, right, bottom; all 0 if there is none), then six for each curve.
/// Lengths are in dots; the display is 96 × 31.
#[no_mangle]
pub extern "C" fn draw() -> *const f32 {
    with(|s| {
        let l = lcd::show(&s.calc);
        let i = ink::ink(&l);
        s.lines.clear();
        s.lines.extend([i.dark.len() as f32, i.light.len() as f32]);
        s.lines.extend(l.cursor.map_or([0.0; 4], |c| c.map(|v| v as f32)));
        s.lines.extend(i.cell.unwrap_or([0.0; 4]));
        s.lines.extend(i.dark.iter().chain(&i.light).flatten().flat_map(|p| [p.0, p.1]));
        s.lines.as_ptr()
    })
}
/// The signs above the dots, one bit each
#[no_mangle]
pub extern "C" fn signs() -> u32 {
    with(|s| {
        if s.calc.off {
            return 0;
        }
        s.calc.signs().iter().filter_map(|n| SIGNS.iter().position(|x| x == n)).fold(0, |v, i| v | 1 << i)
    })
}
#[no_mangle]
pub extern "C" fn contrast() -> u32 {
    with(|s| s.calc.set.contrast as u32)
}
/// Write the settings as text; gives the length
#[no_mangle]
pub extern "C" fn save() -> usize {
    with(|s| {
        let t = s.calc.set.to_text();
        s.buf[..t.len()].copy_from_slice(t.as_bytes());
        t.len()
    })
}
/// Read settings written by `save`
#[no_mangle]
pub extern "C" fn load(len: usize) {
    with(|s| {
        if let Some(t) = s.buf.get(..len).and_then(|b| std::str::from_utf8(b).ok()) {
            s.calc.set = Settings::from_text(t);
        }
    })
}
