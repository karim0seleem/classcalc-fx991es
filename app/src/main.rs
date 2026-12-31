//! ClassCalc ES: a scientific calculator with a small dot display, as a native desktop window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod label;
mod skin;

use classcalc_es_core::calc::Calc;
use classcalc_es_core::display::Settings;
use classcalc_es_core::keys::{self, KEYS};
use classcalc_es_core::{ink, lcd};
use eframe::egui::*;
use skin::{places, SIZE};
use std::path::PathBuf;

/// Size of a unit when the window opens
const SCALE: f32 = 0.67;
/// Where the dots are, and the size of one
const DOTS: (f32, f32, f32) = (97.5, 110.2, 573.0 / 96.0);

#[derive(Default)]
struct Options {
    keys: String,
    shot: Option<PathBuf>,
    /// size of a unit, 0 for the usual one
    scale: f32,
    /// show every other sign of the display at once, from this one on
    signs: Option<usize>,
}
struct Window {
    calc: Calc,
    saved: Settings,
    /// key pressed from the computer keyboard, highlighted briefly
    flash: Option<(&'static str, f64)>,
    shot: Option<PathBuf>,
    signs: Option<usize>,
    frames: u32,
    /// the LCD picture, and what it was made from: dots, cursor, points to a dot, contrast
    lcd: Option<(TextureHandle, Vec<bool>, Option<[i32; 4]>, f32, u8)>,
    /// the key held down with the mouse
    held: Option<&'static str>,
    /// when the cursor last started to blink
    awake: f64,
}

fn settings_file() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA").or(std::env::var_os("HOME"))?).join("ClassCalc-ES").join("settings.txt"))
}
fn main() -> eframe::Result {
    // --keys "2 plus 3 eq" presses keys at start; --shot file.png saves a picture of the window and exits
    let mut o = Options::default();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--keys" => o.keys = args.next().unwrap_or_default(),
            // the two that follow are for making the pictures of the web version
            "--signs" => o.signs = args.next().and_then(|s| s.parse().ok()),
            "--places" => {
                for (id, c, size) in places() {
                    println!("{id} {} {} {} {}", c.x, c.y, size.x, size.y);
                }
                return Ok(());
            }
            "--shot" => o.shot = args.next().map(PathBuf::from),
            "--scale" => o.scale = args.next().and_then(|s| s.parse().ok()).unwrap_or(0.0),
            _ => {}
        }
    }
    let scale = if o.scale > 0.0 { o.scale } else { SCALE };
    let size = SIZE * scale;
    let viewport = ViewportBuilder::default().with_title("ClassCalc ES").with_inner_size(size).with_min_inner_size(SIZE * 0.25).with_clamp_size_to_monitor_size(true).with_icon(icon());
    eframe::run_native("ClassCalc-ES", eframe::NativeOptions { viewport, centered: true, ..Default::default() }, Box::new(move |cc| {
        fonts(&cc.egui_ctx);
        Ok(Box::new(Window::new(o)))
    }))
}
/// The calculator in small, for the title bar and the taskbar
fn icon() -> IconData {
    let mut r = png::Decoder::new(std::io::Cursor::new(include_bytes!("../icon/window.png"))).read_info().expect("window.png");
    let mut rgba = vec![0; r.output_buffer_size().expect("window.png")];
    let size = r.next_frame(&mut rgba).expect("window.png");
    IconData { rgba, width: size.width, height: size.height }
}
/// Use the Windows fonts; nothing is bundled
fn fonts(ctx: &Context) {
    let dir = PathBuf::from(std::env::var_os("WINDIR").unwrap_or("C:\\Windows".into())).join("Fonts");
    let mut f = FontDefinitions::default();
    let usual = f.families[&FontFamily::Proportional].clone();
    for (family, files) in [("narrow", ["ARIALNB.TTF", "segoeuib.ttf"]), ("math", ["timesbi.ttf", "cambriaz.ttf"])] {
        let mut list = vec![];
        for name in files {
            if let Ok(data) = std::fs::read(dir.join(name)) {
                f.font_data.insert(name.into(), FontData::from_owned(data).into());
                list.push(name.to_string());
            }
        }
        list.extend(usual.clone());
        f.families.insert(FontFamily::Name(family.into()), list);
    }
    ctx.set_fonts(f);
}

impl Window {
    fn new(o: Options) -> Self {
        let mut calc = Calc::default();
        if o.shot.is_none() {
            if let Some(s) = settings_file().and_then(|f| std::fs::read_to_string(f).ok()) {
                calc.set = Settings::from_text(&s);
            }
        }
        let mut w = Window { saved: calc.set, calc, signs: o.signs, flash: None, shot: o.shot, frames: 0, lcd: None, held: None, awake: 0.0 };
        for k in o.keys.split_whitespace() {
            let (prefix, id) = k.split_once(':').unwrap_or(("", k));
            match prefix {
                "S" => w.press("shift"),
                "A" => w.press("alpha"),
                _ => {}
            }
            // "120" presses 1, 2, 0
            let digits = id.bytes().all(|b| b.is_ascii_digit());
            let ids = if digits { id.split("").filter(|d| !d.is_empty()).collect() } else { vec![id] };
            for k in ids.into_iter().filter_map(keys::key) {
                w.press(k.id);
            }
        }
        w
    }
    fn press(&mut self, id: &'static str) {
        self.calc.press(id);
        if self.calc.set != self.saved && self.shot.is_none() {
            self.saved = self.calc.set;
            if let Some(f) = settings_file() {
                // settings are a convenience: the calculator still works if they cannot be saved
                let _ = std::fs::create_dir_all(f.parent().unwrap()).and_then(|_| std::fs::write(&f, self.saved.to_text()));
            }
        }
    }
    fn keyboard(&mut self, ui: &Ui) {
        let now = ui.input(|i| i.time);
        let mut hits: Vec<(bool, &'static str)> = vec![];
        let mut alpha = false;
        ui.input(|i| for e in &i.events {
            match e {
                Event::Text(t) => for c in t.chars() {
                    let c = match c { '٠'..='٩' => char::from(b'0' + (c as u32 - 0x660) as u8), c => c };
                    let id = match c {
                        '+' => "plus", '-' => "minus", '*' => "times", '/' => "divide", '.' => "dot", '(' => "lparen", ')' => "rparen", '^' => "powk",
                        's' => "sin", 'c' => "cos", 't' => "tan", 'l' => "ln", 'r' => "sqrt", 'f' => "frac", 'g' => "log10", '%' => { hits.push((true, "lparen")); continue }
                        'x' => { alpha = true; hits.push((false, "rparen")); continue }
                        'p' => { hits.push((true, "exp")); continue }
                        '!' => { hits.push((true, "inv")); continue }
                        ',' => { hits.push((true, "rparen")); continue }
                        '=' => "eq",
                        _ => match KEYS.iter().find(|k| c.is_ascii_digit() && k.id.len() == 1 && k.id.starts_with(c)) { Some(k) => k.id, None => continue },
                    };
                    hits.push((false, id));
                },
                Event::Key { key, pressed: true, .. } => {
                    let id = match key {
                        Key::Enter => "eq", Key::Backspace | Key::Delete => "del", Key::Escape => "ac", Key::ArrowUp => "up", Key::ArrowDown => "down", Key::ArrowLeft => "left", Key::ArrowRight => "right",
                        Key::F1 => "shift", Key::F2 => "alpha", Key::F3 => "mode",
                        _ => continue,
                    };
                    hits.push((false, id));
                }
                _ => {}
            }
        });
        for (shift, id) in hits {
            if shift {
                self.press("shift");
            }
            if alpha && id == "rparen" {
                self.press("alpha");
            }
            self.press(id);
            self.awake = now;
            self.flash = Some((id, now));
        }
    }
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.draw(ui);
    }
}
impl Window {
    fn draw(&mut self, ui: &mut Ui) {
        let all = ui.max_rect();
        ui.painter().rect_filled(all, 0.0, skin::FACE);
        let u = (all.width() / SIZE.x).min(all.height() / SIZE.y);
        let o = all.center() - SIZE * u / 2.0;
        let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(o + vec2(x, y) * u, vec2(w, h) * u);
        self.keyboard(ui);
        self.mouse(ui, &at);
        self.body(ui, u, &at);
        // wake up when the cursor blinks next, or when a key pressed on the keyboard is to rise again
        let now = ui.input(|i| i.time);
        let mut wait = 0.5 - (now - self.awake).rem_euclid(0.5);
        if let Some((_, t)) = self.flash {
            if now - t < 0.12 {
                wait = wait.min(0.12 - (now - t));
            }
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(wait.max(0.001) + 0.001));
        if self.shot.is_some() {
            self.screenshot(ui.ctx());
        }
    }
}
impl Window {
    fn body(&mut self, ui: &mut Ui, u: f32, at: &dyn Fn(f32, f32, f32, f32) -> Rect) {
        let now = ui.input(|i| i.time);
        let pointer = ui.input(|i| i.pointer.hover_pos());
        let places = places();
        skin::case(ui.painter(), u, &|x, y| at(x, y, 0.0, 0.0).min, &|id| {
            let down = self.held == Some(id) || self.flash.is_some_and(|(f, t)| f == id && now - t < 0.12);
            let over = pointer.is_some_and(|q| places.iter().any(|(k, c, size)| *k == id && at(c.x - size.x / 2.0, c.y - size.y / 2.0, size.x, size.y).contains(q)));
            (down, over)
        });
        self.screen(ui, u, at);
    }
    /// A key works at the moment it is pressed, like a real one, wherever the mouse goes after that
    fn mouse(&mut self, ui: &Ui, at: &dyn Fn(f32, f32, f32, f32) -> Rect) {
        let events: Vec<(Pos2, bool)> = ui.input(|i| i.events.iter().filter_map(|e| match e {
            Event::PointerButton { pos, button: PointerButton::Primary, pressed, .. } => Some((*pos, *pressed)),
            _ => None,
        }).collect());
        for (pos, pressed) in events {
            self.held = None;
            if pressed {
                let key = places().into_iter().find(|(_, c, size)| at(c.x - size.x / 2.0, c.y - size.y / 2.0, size.x, size.y).contains(pos));
                if let Some((id, ..)) = key {
                    self.held = Some(id);
                    self.press(id);
                    self.awake = ui.input(|i| i.time);
                }
            }
        }
    }
    fn screen(&mut self, ui: &mut Ui, u: f32, at: &dyn Fn(f32, f32, f32, f32) -> Rect) {
        let (w, h) = (lcd::W as usize, lcd::H as usize);
        let paper = at(DOTS.0, DOTS.1, w as f32 * DOTS.2, h as f32 * DOTS.2);
        let blink = self.shot.is_some() || ((ui.input(|i| i.time) - self.awake) * 2.0) as i64 % 2 == 0;
        let l = lcd::show(&self.calc);
        let cursor = l.cursor.filter(|_| blink);
        if let Some(first) = self.signs {
            skin::signs(ui.painter(), &|x, y| at(x, y, 0.0, 0.0).min, u, &skin::SIGNS.iter().skip(first).step_by(2).map(|s| s.0).collect::<Vec<_>>());
        } else {
            skin::signs(ui.painter(), &|x, y| at(x, y, 0.0, 0.0).min, u, &if self.calc.off { vec![] } else { self.calc.signs() });
        }
        // whole screen pixels for each dot where that changes little
        let ppp = ui.ctx().pixels_per_point();
        let mut d = paper.width() / w as f32 * ppp;
        if (d - d.round()).abs() < 0.1 {
            d = d.round();
        }
        let contrast = self.calc.set.contrast;
        let made = |s: &(TextureHandle, Vec<bool>, Option<[i32; 4]>, f32, u8)| s.1 == l.on && s.2 == cursor && s.3 == d && s.4 == contrast;
        let size = [(w as f32 * d).ceil().max(1.0) as usize, (h as f32 * d).ceil().max(1.0) as usize];
        if !self.lcd.as_ref().is_some_and(made) {
            let img = writing(&l, cursor, d, size, skin::INK.gamma_multiply((0.55 + 0.15 * contrast as f32).min(1.0)));
            let tex = match self.lcd.take() {
                Some((mut t, ..)) => { t.set(img, TextureOptions::LINEAR); t }
                None => ui.ctx().load_texture("lcd", img, TextureOptions::LINEAR),
            };
            self.lcd = Some((tex, l.on, cursor, d, contrast));
        }
        let size = vec2(size[0] as f32, size[1] as f32) / ppp;
        let corner = ((paper.center() - vec2(w as f32, h as f32) * d / ppp / 2.0).to_vec2() * ppp).round() / ppp;
        if let Some(s) = &self.lcd {
            ui.painter().image(s.0.id(), Rect::from_min_size(corner.to_pos2(), size), Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
        }
    }

    fn screenshot(&mut self, ctx: &Context) {
        self.frames += 1;
        ctx.request_repaint();
        // wait a few frames so that fonts and layout have settled
        if self.frames != 4 {
            return;
        }
        let (path, ctx2) = (self.shot.clone().unwrap(), ctx.clone());
        ctx.request_screenshot(move |img| {
            if let Err(e) = save_png(&path, &img) {
                eprintln!("could not save {}: {e}", path.display());
            }
            ctx2.send_viewport_cmd(ViewportCommand::Close);
            ctx2.request_repaint();
        });
    }
}
/// The picture of the display with `d` points to a dot
fn writing(l: &lcd::Lcd, cursor: Option<[i32; 4]>, d: f32, [w, h]: [usize; 2], color: Color32) -> ColorImage {
    let ink::Ink { dark, cell, light } = ink::ink(l);
    let mut cover = cover(&dark, d, [w, h]);
    let mut fill = |r: [f32; 4]| {
        let [x0, y0, x1, y1] = r.map(|v| (v.max(0.0) * d).round() as usize);
        for y in y0..y1.min(h) {
            cover[y * w + x0.min(w)..y * w + x1.min(w)].fill(1.0);
        }
    };
    cell.into_iter().chain(cursor.map(|c| c.map(|v| v as f32))).for_each(&mut fill);
    if !light.is_empty() {
        cover.iter_mut().zip(self::cover(&light, d, [w, h])).for_each(|(c, l)| *c = c.min(1.0 - l));
    }
    ColorImage::new([w, h], cover.into_iter().map(|c| color.gamma_multiply(c)).collect())
}
/// How much of each point the pen covers
fn cover(curves: &[ink::Curve], d: f32, [w, h]: [usize; 2]) -> Vec<f32> {
    let mut cover = vec![0.0f32; w * h];
    for &[a, c, b] in curves {
        let at = |t: f32| {
            let f = |a: f32, c: f32, b: f32| ((1.0 - t) * (1.0 - t) * a + 2.0 * t * (1.0 - t) * c + t * t * b) * d;
            vec2(f(a.0, c.0, b.0), f(a.1, c.1, b.1))
        };
        // a straight one needs no parts
        let bent = ((c.0 - a.0) * (b.1 - a.1) - (c.1 - a.1) * (b.0 - a.0)).abs() > 1e-3;
        let parts = if bent { 5 } else { 1 };
        for k in 0..parts {
            let (p, q) = (at(k as f32 / parts as f32), at((k + 1) as f32 / parts as f32));
            let (r, v) = (d / 2.0, q - p);
            let span = |a: f32, b: f32, n: usize| ((a.min(b) - r - 1.0).max(0.0) as usize)..(((a.max(b) + r + 2.0) as usize).min(n));
            for y in span(p.y, q.y, h) {
                for x in span(p.x, q.x, w) {
                    let m = vec2(x as f32 + 0.5, y as f32 + 0.5) - p;
                    let t = (m.dot(v) / v.length_sq().max(1e-9)).clamp(0.0, 1.0);
                    let o = &mut cover[y * w + x];
                    *o = o.max((r - (m - v * t).length() + 0.5).clamp(0.0, 1.0));
                }
            }
        }
    }
    cover
}
fn save_png(path: &std::path::Path, img: &ColorImage) -> Result<(), Box<dyn std::error::Error>> {
    let bytes: Vec<u8> = img.pixels().iter().flat_map(|p| p.to_array()).collect();
    let mut e = png::Encoder::new(std::fs::File::create(path)?, img.resolution()[0] as u32, img.resolution()[1] as u32);
    e.set_color(png::ColorType::Rgba);
    e.write_header()?.write_image_data(&bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use classcalc_es_core::calc::Shown;

    struct Bench {
        ctx: Context,
        w: Window,
        time: f64,
    }
    impl Bench {
        fn new(size: Vec2) -> (Self, Rect) {
            // a picture path keeps the test away from the saved settings
            let mut w = Window::new(Options { shot: Some(PathBuf::from("unused")), ..Options::default() });
            w.frames = 100;
            let mut b = Bench { ctx: Context::default(), w, time: 0.0 };
            let screen = Rect::from_min_size(Pos2::ZERO, size);
            b.frame(screen, vec![]);
            (b, screen)
        }
        fn frame(&mut self, screen: Rect, events: Vec<Event>) {
            self.time += 0.05;
            let input = RawInput { screen_rect: Some(screen), time: Some(self.time), events, ..Default::default() };
            let w = &mut self.w;
            self.ctx.run_ui(input, |ui| w.draw(ui)).textures_delta.clear();
        }
        /// Move, press and release over separate frames, at a point in calculator units
        fn click(&mut self, screen: Rect, x: f32, y: f32) {
            let u = (screen.width() / SIZE.x).min(screen.height() / SIZE.y);
            let pos = screen.center() + (vec2(x, y) - SIZE / 2.0) * u;
            let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
            self.frame(screen, vec![Event::PointerMoved(pos)]);
            self.frame(screen, vec![button(true)]);
            self.frame(screen, vec![button(false)]);
        }
        fn result(&self) -> String {
            self.w.calc.result.as_ref().map_or(String::new(), |s: &Shown| lcd::result(&self.w.calc, s).plain())
        }
        fn key(&mut self, screen: Rect, id: &str) {
            let c = places().into_iter().find(|p| p.0 == id).unwrap().1;
            self.click(screen, c.x, c.y);
        }
    }
    #[test]
    fn every_key_is_there_once_and_none_overlap() {
        let v = places();
        assert_eq!(v.len(), KEYS.len());
        for k in KEYS {
            assert_eq!(v.iter().filter(|p| p.0 == k.id).count(), 1, "{}", k.id);
        }
        for (i, a) in v.iter().enumerate() {
            for b in &v[i + 1..] {
                let (d, room) = ((a.1 - b.1).abs(), (a.2 + b.2) / 2.0);
                assert!(d.x >= room.x - 6.0 || d.y >= room.y - 6.0, "{} {}", a.0, b.0);
            }
        }
    }
    #[test]
    fn mouse_works_at_any_window_size() {
        for size in [SIZE, SIZE * 0.8, vec2(300.0, 420.0), vec2(1500.0, 1000.0)] {
            let (mut b, s) = Bench::new(size);
            for id in ["7", "times", "8", "eq"] {
                b.key(s, id);
            }
            assert_eq!(b.result(), "56");
            for id in ["ac", "shift", "ln", "0", "right", "plus", "sin", "9", "0", "rparen", "eq"] {
                b.key(s, id);
            }
            assert_eq!(b.result(), "2");
        }
    }
    #[test]
    fn the_icon_can_be_read() {
        let i = icon();
        assert_eq!(i.rgba.len(), (i.width * i.height * 4) as usize);
    }
    #[test]
    fn keyboard_works() {
        let (mut b, s) = Bench::new(SIZE * SCALE);
        for c in ["s", "3", "0", ")"] {
            b.frame(s, vec![Event::Text(c.into())]);
        }
        b.frame(s, vec![Event::Key { key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
        assert_eq!(b.result(), "1/2");
    }
}
