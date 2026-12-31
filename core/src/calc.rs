//! The state of the calculator: modes, menus, editors and what each key does.
use crate::display::*;
use crate::engine::*;
use crate::keys;
use crate::num::*;
use crate::solvers::*;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    Comp,
    Cmplx,
    Stat,
    Base,
    /// 1, 2: two or three unknowns; 3, 4: degree two or three
    Eqn(usize),
    Matrix,
    Table,
    Vector,
    /// degree, sign
    Ineq(usize, &'static str),
    Verif,
    Dist,
}
/// What a calculation gave
#[derive(Debug, Clone, PartialEq)]
pub enum Out {
    Val(Val),
    Pair([(&'static str, Num); 2]),
    Rem(i64, i64),
    Word(&'static str),
    Base(i64),
}
#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    pub out: Out,
    pub view: View,
    pub polar: bool,
    /// real and imaginary parts on two lines
    pub split: bool,
    /// columns the result is scrolled by, in letters
    pub scroll: i32,
}
impl Shown {
    fn new(out: Out) -> Shown {
        Shown { out, view: View::default(), polar: false, split: false, scroll: 0 }
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum List {
    /// coefficients of an equation or inequality
    Coef,
    Mat(usize),
    Vct(usize),
    Stat,
    Table,
    /// x values and results of a distribution
    Dist,
}
#[derive(Debug, Clone, PartialEq)]
pub enum Ask {
    /// variables still to be asked for, and whether SOLVE follows
    Vars(Vec<&'static str>, usize, bool),
    /// 0 start, 1 end, 2 step
    Range(usize),
    /// index in the list of parameters of the distribution
    Dist(usize),
}
#[derive(Debug, Clone, PartialEq)]
pub enum Scr {
    Calc,
    Menu(String, usize),
    Grid(List, usize, usize),
    Ask(Ask),
    /// answers one at a time: name, value
    Answers(Vec<(String, Val)>, usize, View),
    Error(Err),
    /// words that stay until a key is pressed
    Ineq(Rich, Rich),
    /// the root, left - right there, and whether the search has ended
    Solved(f64, f64, bool),
    /// the number of a constant or a conversion
    Number(bool, String),
    /// what to reset: 1 setup, 2 memory, 3 all; asked, then done
    Reset(usize, bool),
    /// clearing the statistics when their type changes
    ClearStat(usize),
    Contrast,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hold {
    Sto,
    Rcl,
}
pub const DISTS: [&str; 7] = ["Normal PD", "Normal CD", "InvrNorm", "Binomial PD", "Binomial CD", "Poisson PD", "Poisson CD"];
const DIST_ASKS: [&[&str]; 7] = [&["x", "σ", "\u{e106}"], &["Lower", "Upper", "σ", "\u{e106}"], &["Area", "σ", "\u{e106}"], &["x", "N", "p"], &["x", "N", "p"], &["x", "\u{e106}"], &["x", "\u{e106}"]];

pub struct Calc {
    pub set: Settings,
    pub shift: bool,
    pub alpha: bool,
    pub hold: Option<Hold>,
    pub mode: Mode,
    pub scr: Scr,
    /// where a menu goes back to
    prev: Scr,
    pub ed: Editor,
    pub result: Option<Shown>,
    /// a template takes in what follows the cursor
    grab: bool,
    /// statements after a colon that wait for =
    pub pending: Vec<Vec<Node>>,
    pub hist: Vec<(Vec<Node>, Shown)>,
    pub hpos: Option<usize>,
    /// the expression worked on last, which an arrow brings back when nothing is written
    last: Vec<Node>,
    /// a calculation from the list is being changed
    changing: bool,
    /// = asks for the variables again
    again: Option<Vec<Node>>,
    pub vars: HashMap<String, Val>,
    pub ans: Val,
    pub pre_ans: Val,
    pub base: Base,
    pub coef: Vec<Vec<Num>>,
    pub mats: [Option<Vec<Vec<Num>>>; 4],
    pub vcts: [Option<Vec<Num>>; 4],
    pub stat_kind: usize,
    pub stat: Vec<[Num; 3]>,
    /// the two functions of the table, and which one is being written
    pub fx: [Vec<Node>; 2],
    pub table_g: bool,
    range: [Num; 3],
    pub table: Vec<(Num, [Option<f64>; 2])>,
    pub dist: usize,
    pub dist_list: Option<(Vec<Num>, Vec<f64>)>,
    dist_vals: HashMap<&'static str, Num>,
    /// the x values written last
    xs: Vec<Num>,
    /// the expression CALC and SOLVE work on
    pub sum: Vec<Node>,
    /// Pol, Rec and ÷R have more to show than a value
    note: Option<Out>,
    pub off: bool,
}
impl Default for Calc {
    fn default() -> Self {
        let zero = || Val::R(Num::int(0));
        let mut c = Calc {
            set: Settings::default(), shift: false, alpha: false, hold: None, mode: Mode::Comp, scr: Scr::Calc, prev: Scr::Calc, ed: Editor::default(), result: None, grab: false, pending: vec![],
            hist: vec![], hpos: None, last: vec![], changing: false, again: None, vars: HashMap::new(), ans: zero(), pre_ans: zero(), base: Base::Dec, coef: vec![], mats: [None, None, None, None], vcts: [None, None, None, None],
            stat_kind: 0, stat: vec![], fx: [vec![], vec![]], table_g: false, range: [Num::int(1), Num::int(5), Num::int(1)], table: vec![], dist: 0, dist_list: None, dist_vals: HashMap::new(), xs: vec![], sum: vec![], note: None, off: false,
        };
        c.reset_dist();
        c
    }
}
type Items = Vec<(&'static str, &'static str)>;
/// The pages of a menu: lines above the choices, choices per line, and (writing, action) of each choice
pub struct Menu {
    pub head: &'static str,
    pub columns: usize,
    pub pages: Vec<Items>,
}
fn name_of(i: usize) -> &'static str {
    ["A", "B", "C", "Ans"][i]
}
impl Calc {
    fn reset_dist(&mut self) {
        self.dist_vals = DIST_ASKS.concat().into_iter().map(|k| (k, Num::int((k == "σ") as i64))).collect();
    }
    /// One-line notation?
    pub fn line(&self) -> bool {
        match self.mode {
            Mode::Comp | Mode::Cmplx | Mode::Table | Mode::Verif | Mode::Eqn(_) | Mode::Ineq(..) => !self.set.math_in,
            _ => true,
        }
    }
    fn editing_line(&self) -> bool {
        self.line() || matches!(self.scr, Scr::Grid(..))
    }
    /// Settings as they apply in this mode
    pub fn shown_set(&self) -> Settings {
        Settings { math_in: !self.line(), ..self.set }
    }
    /// What stands in the place of the result while there is none
    pub fn idle(&self) -> Option<&'static str> {
        match self.mode {
            Mode::Verif => Some("TRUE/FALSE"),
            Mode::Table | Mode::Eqn(_) | Mode::Ineq(..) => None,
            _ if self.line() => Some("0"),
            _ => None,
        }
    }
    pub fn menu(&self, id: &str) -> Menu {
        let m = |head, columns, pages: &[&[(&'static str, &'static str)]]| Menu { head, columns, pages: pages.iter().map(|p| p.to_vec()).collect() };
        let two = self.stat_kind > 0;
        match id {
            "mode" => m("", 2, &[&[("COMP", "mode:comp"), ("CMPLX", "mode:cmplx"), ("STAT", "menu:stattype"), ("BASE−N", "mode:base"), ("EQN", "menu:eqn"), ("MATRIX", "menu:matdim"), ("TABLE", "mode:table"), ("VECTOR", "menu:vctdim")],
                &[("INEQ", "menu:ineq"), ("VERIF", "mode:verif"), ("DIST", "menu:dist")]]),
            "setup" => m("", 2, &[&[("MthIO", "menu:mthio"), ("LineIO", "set:line"), ("Deg", "set:deg"), ("Rad", "set:rad"), ("Gra", "set:gra"), ("Fix", "menu:fix"), ("Sci", "menu:sci"), ("Norm", "menu:norm")],
                &[("ab/c", "set:mixed"), ("d/c", "set:improper"), ("CMPLX", "menu:setcmplx"), ("STAT", "menu:setstat"), ("TABLE", "menu:settable"), ("Rdec", "menu:setrdec"), ("Disp", "menu:setdisp"), ("◀CONT▶", "contrast")]]),
            "mthio" => m("Result Format?", 2, &[&[("MathO", "set:matho"), ("LineO", "set:lineo")]]),
            "fix" => m("Fix 0~9?", 0, &[&[]]),
            "sci" => m("Sci 0~9?", 0, &[&[]]),
            "norm" => m("Norm 1~2?", 0, &[&[]]),
            "setcmplx" => m("Complex Result?", 2, &[&[("a+bⅈ", "set:abi"), ("r∠θ", "set:polar")]]),
            "setstat" => m("Frequency?", 2, &[&[("ON", "set:freq"), ("OFF", "set:nofreq")]]),
            "settable" => m("Select Type?", 1, &[&[("f(𝑥)", "set:f"), ("f(𝑥),g(𝑥)", "set:fg")]]),
            "setrdec" => m("Recur Decimal?", 2, &[&[("ON", "set:rdec"), ("OFF", "set:nordec")]]),
            "setdisp" => m("Decimal Point?", 2, &[&[("Dot", "set:dot"), ("Comma", "set:comma")]]),
            "hyp" => m("", 2, &[&[("sinh", "sinh("), ("cosh", "cosh("), ("tanh", "tanh("), ("sinh⁻", "sinh⁻¹("), ("cosh⁻", "cosh⁻¹("), ("tanh⁻", "tanh⁻¹(")]]),
            "clr" => m("Clear?", 2, &[&[("Setup", "reset:1"), ("Memory", "reset:2"), ("All", "reset:3")]]),
            "drg" => m("", 2, &[&[("º", "º"), ("ʳ", "ʳ"), ("ᵍ", "ᵍ")]]),
            "cmplx" => m("", 2, &[&[("arg", "arg("), ("Conjg", "Conjg("), ("▸r∠θ", "▸r∠θ"), ("▸a+bⅈ", "▸a+bi")]]),
            "base" => m("", 2, &[&[("and", "and"), ("or", "or"), ("𝑥or", "xor"), ("𝑥nor", "xnor"), ("Not", "Not("), ("Neg", "Neg(")], &[("d", "base:d"), ("h", "base:h"), ("b", "base:b"), ("o", "base:o")]]),
            "eqn" => m("", 1, &[&[("aₙX+bₙY=cₙ", "eqn:1"), ("aₙX+bₙY+cₙZ=dₙ", "eqn:2"), ("aX²+bX+c=0", "eqn:3"), ("aX³+bX²+cX+d=0", "eqn:4")]]),
            "ineq" => m("", 1, &[&[("aX²+bX+c", "menu:ineq2"), ("aX³+bX²+cX+d", "menu:ineq3")]]),
            "ineq2" => m("", 1, &[&[("aX²+bX+c>0", "ineq:2>"), ("aX²+bX+c<0", "ineq:2<"), ("aX²+bX+c≥0", "ineq:2≥"), ("aX²+bX+c≤0", "ineq:2≤")]]),
            "ineq3" => m("", 1, &[&[("aX³+bX²+cX+d>0", "ineq:3>"), ("aX³+bX²+cX+d<0", "ineq:3<"), ("aX³+bX²+cX+d≥0", "ineq:3≥"), ("aX³+bX²+cX+d≤0", "ineq:3≤")]]),
            "verify" => m("", 2, &[&[("=", "="), ("≠", "≠"), (">", ">"), ("<", "<"), ("≥", "≥"), ("≤", "≤")]]),
            "stattype" | "newtype" => m("", 2, &[&[("1−VAR", "stat:0"), ("ᴀ+ʙX", "stat:1"), ("_+ᴄX²", "stat:2"), ("ln X", "stat:3"), ("ℯ^X", "stat:4"), ("ᴀ•ʙ^X", "stat:5"), ("ᴀ•X^ʙ", "stat:6"), ("1/X", "stat:7")]]),
            "statedit" => m("", 2, &[&[("Type", "menu:newtype"), ("Data", "stat:data"), ("Edit", "menu:statrow")]]),
            "statrow" => m("", 2, &[&[("Ins", "stat:ins"), ("Del−A", "stat:dela")]]),
            "stat" => m("", 2, &[&[("Type", "menu:newtype"), ("Data", "stat:data"), ("Sum", "menu:sum"), ("Var", "menu:var"), if two { ("Reg", "menu:reg") } else { ("Distr", "menu:distr") }, ("MinMax", "menu:minmax")]]),
            "sum" if two => m("", 2, &[&[("Σ𝑥²", "stat:Σx²"), ("Σ𝑥", "stat:Σx"), ("Σ𝑦²", "stat:Σy²"), ("Σ𝑦", "stat:Σy"), ("Σ𝑥𝑦", "stat:Σxy"), ("Σ𝑥³", "stat:Σx³"), ("Σ𝑥²𝑦", "stat:Σx²y"), ("Σ𝑥⁴", "stat:Σx⁴")]]),
            "sum" => m("", 2, &[&[("Σ𝑥²", "stat:Σx²"), ("Σ𝑥", "stat:Σx")]]),
            "var" if two => m("", 2, &[&[("n", "stat:n"), ("Ⓧ", "stat:x̄"), ("σ𝑥", "stat:σx"), ("s𝑥", "stat:sx"), ("Ⓝ", "stat:ȳ"), ("σ𝑦", "stat:σy"), ("s𝑦", "stat:sy")]]),
            "var" => m("", 2, &[&[("n", "stat:n"), ("Ⓧ", "stat:x̄"), ("σ𝑥", "stat:σx"), ("s𝑥", "stat:sx")]]),
            "minmax" if two => m("", 2, &[&[("minX", "stat:min(x)"), ("maxX", "stat:max(x)"), ("minY", "stat:min(y)"), ("maxY", "stat:max(y)")]]),
            "minmax" => m("", 2, &[&[("minX", "stat:min(x)"), ("maxX", "stat:max(x)"), ("Q1", "stat:Q1"), ("med", "stat:Med"), ("Q3", "stat:Q3")]]),
            "distr" => m("", 2, &[&[("P(", "P("), ("Q(", "Q("), ("R(", "R("), ("▸t", "est:t")]]),
            "reg" if self.stat_kind == 2 => m("", 2, &[&[("ᴀ", "stat:a"), ("ʙ", "stat:b"), ("ᴄ", "stat:c"), ("Ⓨ₁", "est:x1"), ("Ⓨ₂", "est:x2"), ("Ⓩ", "est:y")]]),
            "reg" => m("", 2, &[&[("ᴀ", "stat:a"), ("ʙ", "stat:b"), ("r", "stat:r"), ("Ⓨ", "est:x"), ("Ⓩ", "est:y")]]),
            "matrix" => m("", 2, &[&[("Dim", "menu:matdim"), ("Data", "menu:matdata"), ("MatA", "MatA"), ("MatB", "MatB"), ("MatC", "MatC"), ("MatAns", "MatAns"), ("det", "det("), ("Trn", "Trn(")], &[("Ref", "Ref("), ("Rref", "Rref(")]]),
            "matdim" => m("Matrix?", 2, &[&[("MatA", "menu:dim0"), ("MatB", "menu:dim1"), ("MatC", "menu:dim2")]]),
            "matdata" => m("Matrix?", 2, &[&[("MatA", "mat:0"), ("MatB", "mat:1"), ("MatC", "mat:2")]]),
            "dim0" | "dim1" | "dim2" => m(["MatA(m×n) m×n?", "MatB(m×n) m×n?", "MatC(m×n) m×n?"][id.as_bytes()[3] as usize - 48], 2,
                &[&[("3×3", "dim:33"), ("3×2", "dim:32"), ("3×1", "dim:31"), ("2×3", "dim:23"), ("2×2", "dim:22"), ("2×1", "dim:21")], &[("1×3", "dim:13"), ("1×2", "dim:12"), ("1×1", "dim:11")]]),
            "vector" => m("", 2, &[&[("Dim", "menu:vctdim"), ("Data", "menu:vctdata"), ("VctA", "VctA"), ("VctB", "VctB"), ("VctC", "VctC"), ("VctAns", "VctAns"), ("Dot", "•")]]),
            "vctdim" => m("Vector?", 2, &[&[("VctA", "menu:len0"), ("VctB", "menu:len1"), ("VctC", "menu:len2")]]),
            "vctdata" => m("Vector?", 2, &[&[("VctA", "vct:0"), ("VctB", "vct:1"), ("VctC", "vct:2")]]),
            "len0" | "len1" | "len2" => m(["VctA(m) m?", "VctB(m) m?", "VctC(m) m?"][id.as_bytes()[3] as usize - 48], 2, &[&[("3", "len:3"), ("2", "len:2")]]),
            "dist" => m("", 1, &[&[("Normal PD", "dist:0"), ("Normal CD", "dist:1"), ("Inverse Normal", "dist:2"), ("Binomial PD", "menu:way3")], &[("Binomial CD", "menu:way4"), ("Poisson PD", "menu:way5"), ("Poisson CD", "menu:way6")]]),
            "way3" => m("", 2, &[&[("List", "list:3"), ("Var", "dist:3")]]),
            "way4" => m("", 2, &[&[("List", "list:4"), ("Var", "dist:4")]]),
            "way5" => m("", 2, &[&[("List", "list:5"), ("Var", "dist:5")]]),
            _ => m("", 2, &[&[("List", "list:6"), ("Var", "dist:6")]]),
        }
    }

    /* ---------- keys ---------- */
    pub fn press(&mut self, id: &str) {
        let Some(k) = keys::key(id) else { return };
        if self.off {
            if id == "on" {
                self.off = false;
            }
            return;
        }
        match id {
            "shift" => {
                (self.shift, self.alpha, self.hold) = (!self.shift, false, None);
                return;
            }
            "alpha" => {
                (self.alpha, self.shift, self.hold) = (!self.alpha, false, None);
                return;
            }
            _ => {}
        }
        let (shift, alpha) = (std::mem::take(&mut self.shift), std::mem::take(&mut self.alpha));
        if let Some(h) = self.hold.take() {
            if let Some(v) = VARS.iter().find(|v| k.alpha.0 == **v) {
                self.recall(h, v);
                return;
            }
        }
        let typing = matches!(self.scr, Scr::Calc | Scr::Grid(..) | Scr::Ask(_));
        let hex = ["neg", "dms", "hyp", "sin", "cos", "tan"].iter().position(|x| *x == id);
        let base = ["square", "powk", "log10", "ln"].iter().position(|x| *x == id);
        let a = match (self.mode == Mode::Base && typing, hex, base) {
            (true, Some(i), _) if !shift && self.base == Base::Hex => ["hex:A", "hex:B", "hex:C", "hex:D", "hex:E", "hex:F"][i],
            (true, _, Some(i)) if !shift => {
                self.base = [Base::Dec, Base::Hex, Base::Bin, Base::Oct][i];
                if let Some(Shown { out: Out::Base(v), .. }) = &self.result {
                    if self.base.check(*v).is_err() {
                        self.fail(Err::Math);
                    }
                }
                return;
            }
            _ if shift => k.shift.0,
            _ if alpha => k.alpha.0,
            _ => k.main,
        };
        // in complex mode the key ENG writes i
        let a = if a == "eng" && self.mode == Mode::Cmplx && self.result.is_none() { "i" } else { a };
        if !a.is_empty() {
            self.act(a, id);
        }
    }
    fn act(&mut self, a: &str, id: &str) {
        match a {
            "off" => {
                self.off = true;
                self.home();
                return;
            }
            "mode" | "setup" if !matches!(self.scr, Scr::Error(_) | Scr::Reset(..)) => return self.open(a),
            _ => {}
        }
        match self.scr.clone() {
            Scr::Menu(m, page) => self.in_menu(&m, page, a),
            Scr::Error(_) => match a {
                "left" | "right" => {
                    self.scr = self.prev.clone();
                    self.result = None;
                }
                "ac" | "on" => {
                    self.scr = self.prev.clone();
                    self.result = None;
                    if !matches!(self.scr, Scr::Grid(..)) {
                        self.ed.clear();
                    }
                }
                _ => {}
            },
            Scr::Reset(what, false) => match a {
                "eq" => self.reset(what),
                "ac" | "on" => self.scr = self.prev.clone(),
                _ => {}
            },
            Scr::Reset(..) => {
                if a == "ac" || a == "on" {
                    self.home();
                }
            }
            Scr::ClearStat(kind) => match a {
                "eq" => {
                    self.stat.clear();
                    self.stat_kind = kind;
                    self.enter(Mode::Stat);
                    self.scr = Scr::Grid(List::Stat, 0, 0);
                }
                "ac" | "on" => self.scr = self.prev.clone(),
                _ => {}
            },
            Scr::Contrast => match a {
                "left" => self.set.contrast = (self.set.contrast - 1).max(1),
                "right" => self.set.contrast = (self.set.contrast + 1).min(9),
                "ac" | "on" => self.scr = self.prev.clone(),
                _ => {}
            },
            Scr::Number(conv, mut s) => match a {
                "ac" | "on" => self.scr = self.prev.clone(),
                "del" => {
                    s.pop();
                    self.scr = Scr::Number(conv, s);
                }
                d if d.len() == 1 && d.as_bytes()[0].is_ascii_digit() => {
                    s.push_str(d);
                    if s.len() < 2 {
                        self.scr = Scr::Number(conv, s);
                    } else if (1..=40).contains(&s.parse::<usize>().unwrap_or(0)) {
                        self.scr = self.prev.clone();
                        self.put(&format!("{}:{}", if conv { "conv" } else { "const" }, s.trim_start_matches('0')));
                    } else {
                        self.scr = Scr::Number(conv, String::new());
                    }
                }
                _ => {}
            },
            Scr::Answers(list, i, view) => match a {
                "eq" | "down" if i + 1 < list.len() => self.scr = Scr::Answers(list, i + 1, View::default()),
                "up" if i > 0 => self.scr = Scr::Answers(list, i - 1, View::default()),
                "eq" | "ac" | "on" if self.mode == Mode::Dist => self.scr = Scr::Ask(Ask::Dist(0)),
                "eq" | "ac" | "on" => self.scr = Scr::Grid(List::Coef, 0, 0),
                "sd" => {
                    let v = next_view(&Out::Val(list[i].1.clone()), view, &self.shown_set());
                    self.scr = Scr::Answers(list, i, v);
                }
                _ => {}
            },
            Scr::Ineq(..) => {
                if ["eq", "ac", "on"].contains(&a) {
                    self.scr = Scr::Grid(List::Coef, 0, 0);
                }
            }
            Scr::Solved(x, _, done) => match a {
                "eq" if !done => self.search(x),
                "eq" | "solve" | "calc" => {
                    self.scr = Scr::Calc;
                    self.ed = Editor::with(&self.sum.clone());
                    self.calc_key(a != "calc");
                }
                // from the left arrow on the cursor stands at the end, from the right one at the start
                "left" | "right" => {
                    self.scr = Scr::Calc;
                    self.ed = Editor::with(&self.sum.clone());
                    self.ed.go(a == "left");
                    self.changing = true;
                }
                "up" | "down" | "del" | "ins" | "sd" | "abc" | "eng" | "engback" | "fact" | "°" => {}
                _ => {
                    // from here on it is as after any result
                    self.scr = Scr::Calc;
                    self.ed = Editor { idle: true, ..Editor::with(&self.sum.clone()) };
                    self.result = Some(Shown::new(Out::Val(self.ans.clone())));
                    self.on_calc(a, id);
                }
            },
            Scr::Ask(ask) => self.on_ask(ask, a),
            Scr::Grid(l, r, c) => self.on_grid(l, r, c, a),
            Scr::Calc => self.on_calc(a, id),
        }
    }
    pub fn open(&mut self, id: &str) {
        if !matches!(self.scr, Scr::Menu(..)) {
            self.prev = self.scr.clone();
        }
        self.scr = Scr::Menu(id.into(), 0);
    }
    fn home(&mut self) {
        self.scr = Scr::Calc;
        self.ed = Editor::default();
        self.changing = false;
        (self.result, self.hpos, self.again, self.grab) = (None, None, None, false);
        self.pending.clear();
        if self.mode == Mode::Table {
            self.table_g = false;
            self.ed = Editor::with(&self.fx[0]);
            self.ed.go(false);
        }
    }
    fn fail(&mut self, e: Err) {
        self.prev = self.scr.clone();
        self.scr = Scr::Error(e);
    }
    fn reset(&mut self, what: usize) {
        let keep = (self.set, std::mem::take(&mut self.vars), self.ans.clone(), self.pre_ans.clone());
        let old = std::mem::take(self);
        self.prev = Scr::Calc;
        match what {
            1 => {
                (self.vars, self.ans, self.pre_ans) = (keep.1, keep.2, keep.3);
                (self.mats, self.vcts, self.stat, self.stat_kind) = (old.mats, old.vcts, old.stat, old.stat_kind);
            }
            2 => {
                self.set = keep.0;
                self.mode = old.mode;
                (self.mats, self.vcts, self.stat, self.stat_kind, self.coef) = (old.mats, old.vcts, old.stat, old.stat_kind, old.coef);
            }
            _ => {}
        }
        self.scr = Scr::Reset(what, true);
    }
    fn in_menu(&mut self, m: &str, page: usize, a: &str) {
        let menu = self.menu(m);
        let digit = a.parse::<usize>().ok().filter(|_| a.len() == 1);
        match a {
            "ac" | "on" => self.scr = self.prev.clone(),
            "down" if page + 1 < menu.pages.len() => self.scr = Scr::Menu(m.into(), page + 1),
            "up" if page > 0 => self.scr = Scr::Menu(m.into(), page - 1),
            _ => {
                let Some(d) = digit else { return };
                match m {
                    "fix" => return self.setting(|s| s.fmt = Fmt::Fix(d)),
                    "sci" => return self.setting(|s| s.fmt = Fmt::Sci(if d == 0 { 10 } else { d })),
                    "norm" if d == 1 || d == 2 => return self.setting(|s| s.fmt = if d == 1 { Fmt::Norm1 } else { Fmt::Norm2 }),
                    _ => {}
                }
                if let Some(item) = d.checked_sub(1).and_then(|i| menu.pages[page].get(i)) {
                    self.choose(m, item.1);
                }
            }
        }
    }
    fn setting(&mut self, f: impl Fn(&mut Settings)) {
        let line = self.set.math_in;
        f(&mut self.set);
        self.scr = self.prev.clone();
        if line != self.set.math_in {
            // the old lines cannot be shown in the other notation
            self.hist.clear();
            self.home();
        } else if matches!(self.scr, Scr::Calc) && self.result.is_none() && self.mode != Mode::Table {
            self.ed.clear();
        }
    }
    fn enter(&mut self, mode: Mode) {
        self.mode = mode;
        self.hist.clear();
        self.home();
    }
    fn choose(&mut self, from: &str, a: &str) {
        let Some((kind, v)) = a.split_once(':') else {
            if a == "contrast" {
                self.scr = Scr::Contrast;
            } else {
                self.scr = self.prev.clone();
                self.put(a);
            }
            return;
        };
        let n = v.parse::<usize>().unwrap_or(0);
        match kind {
            "menu" => self.scr = Scr::Menu(v.into(), 0),
            "mode" => self.enter(match v { "comp" => Mode::Comp, "cmplx" => Mode::Cmplx, "base" => Mode::Base, "table" => Mode::Table, _ => Mode::Verif }),
            "reset" => self.scr = Scr::Reset(n, false),
            "set" => self.setting(|s| match v {
                "matho" => (s.math_in, s.exact_out) = (true, true),
                "lineo" => (s.math_in, s.exact_out) = (true, false),
                "line" => s.math_in = false,
                "deg" => s.angle = Angle::Deg,
                "rad" => s.angle = Angle::Rad,
                "gra" => s.angle = Angle::Gra,
                "mixed" | "improper" => s.mixed = v == "mixed",
                "abi" | "polar" => s.polar = v == "polar",
                "freq" | "nofreq" => s.stat_freq = v == "freq",
                "f" | "fg" => s.table_g = v == "fg",
                "rdec" | "nordec" => s.recur = v == "rdec",
                _ => s.comma = v == "comma",
            }),
            "eqn" => {
                self.enter(Mode::Eqn(n));
                self.coef = match n { 1 => vec![vec![Num::int(0); 3]; 2], 2 => vec![vec![Num::int(0); 4]; 3], _ => vec![vec![Num::int(0); n]] };
                self.scr = Scr::Grid(List::Coef, 0, 0);
            }
            "ineq" => {
                let deg = v[..1].parse().unwrap();
                self.enter(Mode::Ineq(deg, [">", "<", "≥", "≤"].into_iter().find(|o| v.ends_with(o)).unwrap()));
                self.coef = vec![vec![Num::int(0); deg + 1]];
                self.scr = Scr::Grid(List::Coef, 0, 0);
            }
            "stat" => match v {
                "data" => self.scr = Scr::Grid(List::Stat, 0, 0),
                "ins" | "dela" => {
                    self.scr = self.prev.clone();
                    if let Scr::Grid(_, r, _) = self.scr {
                        if v == "dela" {
                            self.stat.clear();
                            self.scr = Scr::Grid(List::Stat, 0, 0);
                        } else {
                            self.stat.insert(r, [Num::int(0), Num::int(0), Num::int(1)]);
                        }
                    }
                }
                _ if from == "newtype" && !self.stat.is_empty() && n != self.stat_kind => self.scr = Scr::ClearStat(n),
                _ if from == "stattype" || from == "newtype" => {
                    if from == "stattype" {
                        self.stat.clear();
                        self.enter(Mode::Stat);
                    }
                    self.stat_kind = n;
                    self.scr = Scr::Grid(List::Stat, 0, 0);
                }
                _ => {
                    self.scr = self.prev.clone();
                    self.put(a);
                }
            },
            "dim" | "len" => {
                let i = from.as_bytes()[3] as usize - 48;
                let (rows, cols) = if kind == "len" { (1, n) } else { (n / 10, n % 10) };
                let m = vec![vec![Num::int(0); cols]; rows];
                self.enter(if kind == "len" { Mode::Vector } else { Mode::Matrix });
                if kind == "len" { self.vcts[i] = Some(m[0].clone()) } else { self.mats[i] = Some(m) }
                self.scr = Scr::Grid(if kind == "len" { List::Vct(i) } else { List::Mat(i) }, 0, 0);
            }
            "mat" | "vct" => {
                let there = if kind == "mat" { self.mats[n].is_some() } else { self.vcts[n].is_some() };
                if there {
                    self.scr = Scr::Grid(if kind == "mat" { List::Mat(n) } else { List::Vct(n) }, 0, 0);
                } else {
                    self.scr = Scr::Menu(format!("{}{n}", if kind == "mat" { "dim" } else { "len" }), 0);
                }
            }
            "dist" => {
                self.enter(Mode::Dist);
                (self.dist, self.dist_list) = (n, None);
                self.scr = Scr::Ask(Ask::Dist(0));
            }
            "list" => {
                self.enter(Mode::Dist);
                (self.dist, self.dist_list) = (n, Some((self.xs.clone(), vec![])));
                self.scr = Scr::Grid(List::Dist, 0, 0);
            }
            _ => {
                self.scr = self.prev.clone();
                self.put(a);
            }
        }
    }

    /* ---------- typing ---------- */
    fn template_for(&self, a: &str) -> Option<(Kind, bool)> {
        Some(match a {
            "frac" => (Kind::Frac, true),
            "mixed" => (Kind::Mixed, true),
            "sqrt" => (Kind::Sqrt, false),
            "cbrt" => (Kind::Cbrt, false),
            "root" => (Kind::Root, true),
            "pow" => (Kind::Pow, false),
            "logb" => (Kind::LogB, false),
            "pow10" => (Kind::Pow10, false),
            "epow" => (Kind::EPow, false),
            "abs" => (Kind::Abs, false),
            "int" => (Kind::Int, false),
            "deriv" => (Kind::Deriv, false),
            "sum" => (Kind::Sum, false),
            "prod" => (Kind::Prod, false),
            "recur" => (Kind::Recur, false),
            _ => return None,
        })
    }
    /// Write a token or a template at the cursor; after a result it starts a new line
    fn put(&mut self, a: &str) {
        let line = self.editing_line();
        if (a == "mixed" || a == "recur") && line {
            return;
        }
        if self.result.is_some() || matches!(self.scr, Scr::Grid(List::Mat(3) | List::Vct(3), ..)) {
            let list = match self.scr { Scr::Grid(List::Mat(_), ..) => "MatAns", Scr::Grid(List::Vct(_), ..) => "VctAns", _ => "Ans" };
            self.scr = Scr::Calc;
            self.ed.clear();
            (self.result, self.hpos, self.again) = (None, None, None);
            self.pending.clear();
            let on = ["+", "−", "×", "÷", "÷R", "nPr", "nCr", "²", "³", "⁻¹", "!", "%", "pow", "frac", "∠", "•", "=", "º", "ʳ", "ᵍ", "▸r∠θ", "▸a+bi", "and", "or", "xor", "xnor", "≠", ">", "<", "≥", "≤"];
            if on.contains(&a) && !(a == "frac" && !line) || a.starts_with("conv:") || a.starts_with("est:") {
                self.ed.insert(list, line);
            }
        }
        if let Some((k, take)) = self.template_for(a) {
            if line && self.ed.line_sign(a) {
                return;
            }
            if a == "mixed" && self.ed.after_symbol() {
                return;
            }
            let grab = std::mem::take(&mut self.grab);
            self.ed.template(k, take && !grab);
            if grab {
                self.ed.take_next();
            } else if line && k == Kind::Root {
                self.ed.last_slot();
            }
            return;
        }
        self.grab = false;
        if line {
            if (a == ")" || a == ",") && self.ed.close(a) {
                return;
            }
            if ["+", "−", "×", "÷", "=", ":", "nPr", "nCr", ","].contains(&a) {
                self.ed.line_sign(a);
            }
        }
        if !line && ["²", "³", "⁻¹"].contains(&a) && self.ed.after_power() {
            return;
        }
        self.ed.insert(a, line);
    }
    /// Keys that work the same wherever something can be typed. False: not one of them.
    fn edit(&mut self, a: &str) -> bool {
        match a {
            "del" => self.ed.delete(),
            "ins" if self.editing_line() => self.ed.overwrite = !self.ed.overwrite,
            "ins" => self.grab = !self.grab,
            "hyp" | "drg" | "clr" => self.open(a),
            "matrix" | "vector" | "cmplx" | "base" | "stat" | "verify" => {
                let ok = match a { "matrix" => self.mode == Mode::Matrix, "vector" => self.mode == Mode::Vector, "cmplx" => self.mode == Mode::Cmplx, "base" => self.mode == Mode::Base, "verify" => self.mode == Mode::Verif, _ => self.mode == Mode::Stat };
                if ok {
                    self.open(if a == "stat" && matches!(self.scr, Scr::Grid(..)) { "statedit" } else { a });
                }
            }
            "const" | "conv" if self.mode != Mode::Base => {
                self.prev = self.scr.clone();
                self.scr = Scr::Number(a == "conv", String::new());
            }
            "sto" => self.hold = Some(Hold::Sto),
            "rcl" => self.hold = Some(Hold::Rcl),
            "left" | "right" | "up" | "down" | "eq" | "ac" | "on" | "calc" | "solve" | "sd" | "abc" | "eng" | "engback" | "fact" | "m+" | "m−" | "const" | "conv" => return false,
            _ => self.put(a),
        }
        true
    }

    /* ---------- the calculation screen ---------- */
    fn on_calc(&mut self, a: &str, id: &str) {
        if self.mode == Mode::Base && ["²", "³", "⁻¹", "!", ".", "×10", "π", "e", "°", "frac", "mixed", "sqrt", "cbrt", "root", "pow", "log(", "ln(", "abs", "int", "deriv", "sum", "prod", "logb", "recur", "pow10", "epow", "sin(", "cos(", "tan(", "hyp"].contains(&a) {
            return;
        }
        if a == "°" && self.toggle_dms() || a == "del" && self.result.is_some() {
            return;
        }
        if self.edit(a) {
            return;
        }
        let shown = self.result.is_some();
        match a {
            "ac" | "on" => {
                if self.mode == Mode::Table {
                    self.ed.clear();
                    return;
                }
                self.home();
                if a == "on" {
                    self.hist.clear();
                }
            }
            "left" | "right" if shown => {
                if a == "right" && self.scroll_result() {
                    return;
                }
                self.changing = true;
                (self.result, self.hpos, self.again) = (None, None, None);
                self.pending.clear();
                self.ed.go(a == "left");
                self.ed.idle = false;
            }
            "left" | "right" if self.ed.is_empty() && matches!(self.mode, Mode::Comp | Mode::Cmplx) => {
                self.ed = Editor::with(&self.last.clone());
                self.ed.go(a == "left");
                self.changing = true;
            }
            "left" | "right" => self.ed.step(a == "right"),
            "up" | "down" => self.vertical(a == "down"),
            "eq" => self.equals(),
            "calc" | "solve" => self.calc_key(a == "solve"),
            "m+" | "m−" => self.memory(a == "m−"),
            "abc" | "sd" | "eng" | "engback" | "fact" => self.switch(a),
            _ => {}
        }
        let _ = id;
    }
    fn toggle_dms(&mut self) -> bool {
        match &mut self.result {
            Some(Shown { out: Out::Val(Val::R(_)), view, .. }) => {
                *view = View { dms: !view.dms, decimal: view.dms, rounded: view.dms, ..View::default() };
                true
            }
            r => r.is_some(),
        }
    }
    /// Move a result that is wider than the screen
    fn scroll_result(&mut self) -> bool {
        let room = crate::lcd::result_width(self);
        match &mut self.result {
            Some(s) if room - s.scroll * crate::lcd::LETTER > crate::lcd::W => {
                s.scroll += 1;
                true
            }
            _ => false,
        }
    }
    fn vertical(&mut self, down: bool) {
        if self.result.is_none() && self.ed.vertical(down) {
            return;
        }
        if !matches!(self.mode, Mode::Comp | Mode::Cmplx | Mode::Base | Mode::Verif) {
            return;
        }
        let last = self.hist.len().saturating_sub(1);
        let to = match (self.hpos, down) {
            (None, false) if self.result.is_some() => last.checked_sub(1),
            // a calculation called back to be changed stays until AC
            _ if self.result.is_none() && self.changing && !self.ed.is_empty() => None,
            (None, false) => Some(last),
            (Some(i), false) => i.checked_sub(1),
            (Some(i), true) if i < last => Some(i + 1),
            _ => None,
        };
        if let Some(h) = to.and_then(|i| self.hist.get(i)) {
            (self.ed, self.result, self.hpos) = (Editor::with(&h.0), Some(h.1.clone()), to);
        }
    }
    fn switch(&mut self, a: &str) {
        let set = self.shown_set();
        let Some(s) = &mut self.result else { return };
        let v = match (&s.out, a) {
            (Out::Val(Val::C(..)), "sd") => {
                s.split = !s.split;
                return;
            }
            (Out::Val(Val::R(n)), _) => n.clone(),
            _ => return,
        };
        match a {
            "sd" => s.view = next_view(&s.out, s.view, &set),
            "abc" if s.view.eng.is_some() || !v.is_rational() || v.v.fract() == 0.0 => {}
            "abc" => {
                self.set.mixed = !self.set.mixed;
                s.view = View::default();
            }
            "fact" => {
                if v.is_rational() && v.v.fract() == 0.0 && v.v > 0.0 {
                    s.view = View { factor: !s.view.factor, ..View::default() };
                }
            }
            _ => {
                let first = eng_exponent(v.v);
                let e = match s.view.eng {
                    None if a == "eng" => first,
                    None => first + 3,
                    Some(e) => e + if a == "eng" { -3 } else { 3 },
                };
                // no more digits fit past here
                if (v.v / 10f64.powi(e)).abs() < 1e10 && (v.v / 10f64.powi(e)).abs() >= 1e-9 || v.v == 0.0 {
                    s.view = View { eng: Some(e), ..View::default() };
                }
            }
        }
    }
    fn env(&self) -> Env<'static> {
        let named = |i: usize| name_of(i).to_string();
        Env {
            angle: self.set.angle, vars: self.vars.clone(), ans: self.ans.clone(), pre_ans: self.pre_ans.clone(), complex: self.mode == Mode::Cmplx, line: self.editing_line(),
            mats: (0..4).filter_map(|i| Some((named(i), self.mats[i].clone()?))).collect(), vcts: (0..4).filter_map(|i| Some((named(i), self.vcts[i].clone()?))).collect(),
            fix: if let Fmt::Fix(n) = self.set.fmt { Some(n) } else { None }, sci: if let Fmt::Sci(n) = self.set.fmt { Some(n) } else { None }, ..Env::default()
        }
    }
    pub fn stats(&self) -> Res<Stats> {
        let rows: Vec<(f64, f64, f64)> = self.stat.iter().map(|r| (r[0].v, r[1].v, if self.set.stat_freq { r[2].v } else { 1.0 })).collect();
        Stats::new(self.stat_kind, &rows)
    }
    fn work(&mut self, nodes: &[Node]) -> Res<Val> {
        let stats = if self.mode == Mode::Stat { Some(self.stats()) } else { None };
        let uses = nodes.iter().any(|n| n.text().starts_with("stat:") || n.text().starts_with("est:"));
        if let (Some(Err(e)), true) = (&stats, uses) {
            return Err(e.clone());
        }
        let stats = stats.and_then(|s| s.ok());
        let mut env = Env { stats: stats.as_ref(), ..self.env() };
        let v = evaluate(nodes, &mut env)?;
        let (pair, rem, vars) = (env.pair, env.remainder, env.vars);
        // Pol and Rec leave their results in X and Y
        for k in ["x", "y"] {
            if let (true, Some(v)) = (pair.is_some(), vars.get(k)) {
                self.vars.insert(k.into(), v.clone());
            }
        }
        let alone = nodes.first().is_some_and(|n| n.is("Pol(") || n.is("Rec("));
        self.note = if alone { pair.map(Out::Pair) } else { rem.filter(|_| nodes.iter().filter(|n| n.is("÷R")).count() == 1).map(|r| Out::Rem(r.0, r.1)) };
        Ok(v)
    }
    fn remember(&mut self, v: Val) {
        self.pre_ans = std::mem::replace(&mut self.ans, v);
    }
    /// Calculate one statement
    fn statement(&mut self, nodes: &[Node]) -> Res<Shown> {
        self.note = None;
        if self.mode == Mode::Base {
            let ans = if let Val::R(n) = &self.ans { n.v as i64 } else { 0 };
            let v = evaluate_base(nodes, self.base, ans)?;
            self.remember(Val::R(Num::int(v)));
            return Ok(Shown::new(Out::Base(v)));
        }
        let signs = ["=", "≠", ">", "<", "≥", "≤"];
        if self.mode == Mode::Verif {
            let cut: Vec<usize> = (0..nodes.len()).filter(|i| signs.contains(&nodes[*i].text())).collect();
            if cut.is_empty() || cut.len() > 2 {
                return Err(Err::Syntax);
            }
            let mut from = 0;
            let mut vals = vec![];
            for end in cut.iter().copied().chain([nodes.len()]) {
                vals.push(self.work(&nodes[from..end])?.real()?);
                from = end + 1;
            }
            let ok = cut.iter().enumerate().all(|(i, c)| {
                let (x, y) = (vals[i].v, vals[i + 1].v);
                let same = (x - y).abs() <= 1e-11 * x.abs().max(y.abs());
                match nodes[*c].text() { "=" => same, "≠" => !same, ">" => x > y && !same, "<" => x < y && !same, "≥" => x > y || same, _ => x < y || same }
            });
            return Ok(Shown::new(Out::Word(if ok { "TRUE" } else { "FALSE" })));
        }
        // a letter and an equals sign: the right side is calculated and stored
        let set_to = (nodes.len() > 2 && nodes[1].is("=")).then(|| VARS.iter().find(|v| nodes[0].is(v))).flatten();
        let v = self.work(if set_to.is_some() { &nodes[2..] } else { nodes })?;
        if let Some(name) = set_to {
            self.vars.insert(name.to_string(), v.clone());
        }
        match &v {
            Val::M(m) => {
                self.mats[3] = Some(m.clone());
                return Ok(Shown::new(Out::Val(v)));
            }
            Val::V(l) => {
                self.vcts[3] = Some(l.clone());
                return Ok(Shown::new(Out::Val(v)));
            }
            _ => {}
        }
        self.remember(v.clone());
        let mut s = Shown::new(self.note.take().unwrap_or(Out::Val(v.clone())));
        let has = |t: &str| nodes.iter().any(|n| n.is(t));
        s.polar = !has("▸a+bi") && (self.set.polar || has("▸r∠θ"));
        s.view.dms = has("°") && matches!(v, Val::R(_));
        // for one-line results a fraction appears only if one was typed
        if self.line() || !self.set.exact_out {
            let fraction = nodes.iter().any(|n| matches!(n, Node::F(Kind::Frac | Kind::Mixed, _)));
            let soft = matches!(&v, Val::R(n) if n.soft || !n.is_rational());
            s.view.decimal = !fraction || soft;
            s.view.rounded = s.view.decimal;
        }
        Ok(s)
    }
    fn equals(&mut self) {
        if self.mode == Mode::Table {
            return self.table_next();
        }
        if let Some(n) = self.again.clone() {
            self.ed = Editor::with(&n);
            self.result = None;
            return self.calc_key(false);
        }
        let mut queue = if self.result.is_some() && !self.pending.is_empty() {
            std::mem::take(&mut self.pending)
        } else {
            if self.ed.is_empty() {
                return;
            }
            self.ed.root.split(|n| n.is(":")).map(<[Node]>::to_vec).collect()
        };
        if queue.iter().any(Vec::is_empty) {
            return self.fail(Err::Syntax);
        }
        self.last = self.ed.root.clone();
        let now = queue.remove(0);
        self.finish(now, queue);
    }
    fn finish(&mut self, now: Vec<Node>, rest: Vec<Vec<Node>>) {
        match self.statement(&now) {
            Err(e) => self.fail(e),
            Ok(s) => {
                if matches!(s.out, Out::Val(Val::M(_) | Val::V(_))) {
                    self.ed.clear();
                }
                match s.out {
                    Out::Val(Val::M(_)) => return self.scr = Scr::Grid(List::Mat(3), 0, 0),
                    Out::Val(Val::V(_)) => return self.scr = Scr::Grid(List::Vct(3), 0, 0),
                    _ => {}
                }
                self.scr = Scr::Calc;
                self.ed = Editor { idle: true, ..Editor::with(&now) };
                if matches!(self.mode, Mode::Comp | Mode::Cmplx | Mode::Base | Mode::Verif) || self.line() {
                    if self.mode != Mode::Stat && self.mode != Mode::Matrix && self.mode != Mode::Vector {
                        self.hist.push((now, s.clone()));
                        let extra = self.hist.len().saturating_sub(20);
                        self.hist.drain(..extra);
                    }
                }
                (self.result, self.pending, self.hpos) = (Some(s), rest, None);
            }
        }
    }
    fn recall(&mut self, h: Hold, name: &'static str) {
        if h == Hold::Rcl {
            if self.mode == Mode::Table || !matches!(self.scr, Scr::Calc) {
                return self.put(name);
            }
            self.pending.clear();
            return self.finish(vec![tok(name)], vec![]);
        }
        let mut nodes = if self.result.is_some() || self.ed.is_empty() { vec![tok("Ans")] } else { self.ed.root.clone() };
        if !matches!(self.scr, Scr::Calc) {
            return;
        }
        match self.statement(&nodes) {
            Ok(Shown { out: Out::Val(Val::M(_) | Val::V(_)), .. }) => self.fail(Err::Syntax),
            Ok(s) => {
                if let Val::R(_) | Val::C(..) = self.ans {
                    self.vars.insert(name.into(), self.ans.clone());
                }
                nodes.push(tok(&format!("→{}", token(name))));
                self.ed = Editor { idle: true, ..Editor::with(&nodes) };
                self.hist.push((nodes, s.clone()));
                (self.result, self.hpos) = (Some(s), None);
            }
            Err(e) => self.fail(e),
        }
    }
    fn memory(&mut self, minus: bool) {
        let mut nodes = if self.result.is_some() || self.ed.is_empty() { vec![tok("Ans")] } else { self.ed.root.clone() };
        match self.statement(&nodes) {
            Ok(s) => {
                // ÷R leaves only the quotient here
                let s = if let Out::Rem(..) = s.out { Shown::new(Out::Val(self.ans.clone())) } else { s };
                let mut env = self.env();
                let sum = evaluate(&[tok("M"), tok(if minus { "−" } else { "+" }), tok("Ans")], &mut env);
                if let Ok(v) = sum {
                    self.vars.insert("M".into(), v);
                }
                nodes.push(tok(if minus { "M−" } else { "M+" }));
                self.ed = Editor { idle: true, ..Editor::with(&nodes) };
                self.hist.push((nodes, s.clone()));
                (self.result, self.hpos) = (Some(s), None);
            }
            Err(e) => self.fail(e),
        }
    }

    /* ---------- CALC, SOLVE and other questions ---------- */
    fn letters(nodes: &[Node], out: &mut Vec<&'static str>) {
        for n in nodes {
            match n {
                Node::T(t) => {
                    if let Some(v) = VARS.iter().find(|v| *v == t).filter(|v| !out.contains(v)) {
                        out.push(v);
                    }
                }
                Node::F(_, s) => s.iter().for_each(|s| Self::letters(s, out)),
            }
        }
    }
    fn calc_key(&mut self, solve: bool) {
        if !matches!(self.mode, Mode::Comp | Mode::Cmplx) || self.ed.is_empty() || (solve && self.mode != Mode::Comp) {
            return;
        }
        let mut v = vec![];
        Self::letters(&self.ed.root, &mut v);
        if solve {
            if !v.contains(&"x") {
                return self.fail(Err::Variable);
            }
            v.retain(|v| *v != "x");
            v.push("x");
        } else if v.is_empty() {
            return self.equals();
        }
        self.sum = self.ed.root.clone();
        self.last = self.sum.clone();
        (self.result, self.again) = (None, None);
        self.ed = Editor::default();
        self.scr = Scr::Ask(Ask::Vars(v, 0, solve));
    }
    pub fn question(&self, a: &Ask) -> (String, Num) {
        match a {
            Ask::Vars(v, i, solve) => {
                let val = if let Some(Val::R(n)) = self.vars.get(v[*i]) { n.clone() } else { Num::int(0) };
                (if *solve && i + 1 == v.len() { "Solve for X".into() } else { format!("{}?", token(v[*i])) }, val)
            }
            Ask::Range(i) => (["Start?", "End?", "Step?"][*i].into(), self.range[*i].clone()),
            Ask::Dist(i) => {
                let k = DIST_ASKS[self.dist][*i + self.dist_list.is_some() as usize];
                (format!("{}:{k}?", DISTS[self.dist]), self.dist_vals[k].clone())
            }
        }
    }
    fn on_ask(&mut self, ask: Ask, a: &str) {
        match a {
            "ac" | "on" if !self.ed.is_empty() && !matches!(ask, Ask::Vars(..)) => self.ed.clear(),
            "ac" | "on" => match ask {
                Ask::Vars(..) | Ask::Range(_) => self.home(),
                Ask::Dist(_) if self.dist_list.is_some() => self.scr = Scr::Grid(List::Dist, 0, 0),
                Ask::Dist(_) => self.scr = Scr::Ask(Ask::Dist(0)),
            },
            "left" | "right" => self.ed.step(a == "right"),
            "eq" => {
                let mut val = self.question(&ask).1;
                if !self.ed.is_empty() {
                    let nodes = self.ed.root.clone();
                    match self.work(&nodes).and_then(Val::real) {
                        Ok(v) => val = v,
                        Err(e) => return self.fail(e),
                    }
                }
                self.ed = Editor::default();
                self.answer(ask, val);
            }
            _ => {
                self.edit(a);
            }
        }
    }
    fn search(&mut self, guess: f64) {
        let nodes = self.sum.clone();
        if nodes.iter().filter(|n| n.is("=")).count() > 1 {
            return self.fail(Err::Syntax);
        }
        let mut sides = nodes.split(|n| n.is("="));
        let (left, right) = (sides.next().unwrap_or(&[]), sides.next());
        let mut env = self.env();
        match crate::engine::solve(left, right, &mut env, guess) {
            Ok((x, d, done)) => {
                let _ = Num::from_f(x).map(|n| {
                    self.vars.insert("x".into(), Val::R(n.clone()));
                    self.remember(Val::R(n));
                });
                self.ed.idle = true;
                self.scr = Scr::Solved(x, d, done);
            }
            Err(e) => self.fail(e),
        }
    }
    fn answer(&mut self, ask: Ask, val: Num) {
        match ask {
            Ask::Vars(v, i, solve) => {
                self.vars.insert(v[i].into(), Val::R(val.clone()));
                if i + 1 < v.len() {
                    self.scr = Scr::Ask(Ask::Vars(v, i + 1, solve));
                    return;
                }
                let nodes = self.sum.clone();
                self.ed = Editor::with(&nodes);
                self.scr = Scr::Calc;
                if !solve {
                    let mut q: Vec<Vec<Node>> = nodes.split(|n| n.is(":")).map(<[Node]>::to_vec).collect();
                    let now = q.remove(0);
                    self.finish(now, q);
                    if matches!(self.scr, Scr::Calc) && self.pending.is_empty() {
                        self.again = Some(nodes);
                    }
                    return;
                }
                self.search(val.v);
            }
            Ask::Range(i) => {
                self.range[i] = val;
                if i < 2 {
                    self.scr = Scr::Ask(Ask::Range(i + 1));
                } else {
                    self.fill_table();
                }
            }
            Ask::Dist(i) => {
                let asks = &DIST_ASKS[self.dist][self.dist_list.is_some() as usize..];
                self.dist_vals.insert(asks[i], val);
                if i + 1 < asks.len() {
                    self.scr = Scr::Ask(Ask::Dist(i + 1));
                    return;
                }
                if let Some((xs, _)) = self.dist_list.clone() {
                    match xs.iter().map(|x| self.probability(x)).collect::<Res<Vec<_>>>() {
                        Ok(p) => {
                            self.dist_list = Some((xs, p));
                            self.scr = Scr::Grid(List::Dist, 0, 1);
                        }
                        Err(e) => self.fail(e),
                    }
                    return;
                }
                let x = self.dist_vals[asks[0]].clone();
                match self.probability(&x).and_then(Num::new) {
                    Ok(p) => {
                        self.remember(Val::R(p.clone()));
                        self.scr = Scr::Answers(vec![(if self.dist == 2 { "xInv=" } else { "p=" }.into(), Val::R(p))], 0, View::default());
                    }
                    Err(e) => self.fail(e),
                }
            }
        }
    }
    fn probability(&self, x: &Num) -> Res<f64> {
        let v = |k: &str| self.dist_vals[k].v;
        distribution(self.dist, x.v, &[v("Upper"), v("σ"), v("\u{e106}"), v("N"), v("p")])
    }

    /* ---------- tables of numbers ---------- */
    /// Columns: their names in the small letters, and the number of rows that can be reached
    pub fn grid(&self, l: List) -> (Vec<&'static str>, usize) {
        match l {
            List::Coef => (["a", "b", "c", "d"][..self.coef[0].len()].to_vec(), self.coef.len()),
            List::Mat(i) => (vec![""; self.mats[i].as_ref().map_or(1, |m| m[0].len())], self.mats[i].as_ref().map_or(1, Vec::len)),
            List::Vct(i) => (vec![""; self.vcts[i].as_ref().map_or(1, Vec::len)], 1),
            List::Stat => {
                let mut h = vec!["X"];
                h.extend((self.stat_kind > 0).then_some("Y"));
                h.extend(self.set.stat_freq.then_some("FREQ"));
                let most = [80, 40, 26][h.len() - 1];
                (h, (self.stat.len() + 1).min(most))
            }
            List::Table => {
                let mut h = vec!["X", "f(X)"];
                h.extend(self.table_g.then_some("g(X)"));
                (h, self.table.len() + 1)
            }
            List::Dist => (vec!["X", "ANS"], self.dist_list.as_ref().map_or(1, |d| (d.0.len() + 1).min(25))),
        }
    }
    /// A cell: a number, "error" as Err, or nothing
    pub fn cell(&self, l: List, r: usize, c: usize) -> Option<Res<Num>> {
        match l {
            List::Coef => Some(Ok(self.coef[r][c].clone())),
            List::Mat(i) => self.mats[i].as_ref().map(|m| Ok(m[r][c].clone())),
            List::Vct(i) => self.vcts[i].as_ref().map(|v| Ok(v[c].clone())),
            List::Stat => self.stat.get(r).map(|x| Ok(x[if self.stat_kind == 0 && c == 1 { 2 } else { c }].clone())),
            List::Table => self.table.get(r).map(|t| if c == 0 { Ok(t.0.clone()) } else { t.1[c - 1].ok_or(Err::Math).and_then(Num::new) }),
            List::Dist => {
                let (x, p) = self.dist_list.as_ref()?;
                if c == 0 { x.get(r).map(|x| Ok(x.clone())) } else { p.get(r).map(|p| Num::new(*p)) }
            }
        }
    }
    fn set_cell(&mut self, l: List, r: usize, c: usize, v: Num) {
        // tables keep fractions, but not roots or π
        let v = if v.is_rational() { v } else { Num::from_f(v.v).unwrap_or(v) };
        match l {
            List::Coef => self.coef[r][c] = v,
            List::Mat(i) => {
                if let Some(m) = &mut self.mats[i] {
                    m[r][c] = v;
                }
            }
            List::Vct(i) => {
                if let Some(m) = &mut self.vcts[i] {
                    m[c] = v;
                }
            }
            List::Stat => {
                if r >= self.stat.len() {
                    self.stat.push([Num::int(0), Num::int(0), Num::int(1)]);
                }
                let c = if self.stat_kind == 0 && c == 1 { 2 } else { c };
                self.stat[r][c] = v;
            }
            List::Dist => {
                if let Some((x, p)) = &mut self.dist_list {
                    p.clear();
                    if r < x.len() { x[r] = v } else { x.push(v) }
                    self.xs = x.clone();
                }
            }
            List::Table => {}
        }
    }
    fn on_grid(&mut self, l: List, r: usize, c: usize, a: &str) {
        let (heads, rows) = self.grid(l);
        let cols = heads.len();
        let fixed = matches!(l, List::Table | List::Mat(3) | List::Vct(3)) || (l == List::Dist && c == 1);
        let typed = !self.ed.is_empty();
        match a {
            "ac" | "on" if typed => self.ed.clear(),
            "ac" | "on" => match l {
                List::Coef => {
                    if a == "ac" {
                        self.coef.iter_mut().flatten().for_each(|n| *n = Num::int(0));
                        self.scr = Scr::Grid(l, 0, 0);
                    }
                }
                List::Dist => {}
                _ => self.home(),
            },
            "left" | "right" if typed => self.ed.step(a == "right"),
            // lists with an empty row at the end go round from it to the first one; their rows do not run on
            "left" | "right" | "up" | "down" if matches!(l, List::Stat | List::Table | List::Dist) => {
                self.scr = match a {
                    "left" => Scr::Grid(l, r, c.saturating_sub(1)),
                    "right" => Scr::Grid(l, r, (c + 1).min(cols - 1)),
                    "up" => Scr::Grid(l, (r + rows - 1) % rows, c),
                    _ => Scr::Grid(l, (r + 1) % rows, c),
                }
            }
            "left" => self.scr = if c > 0 { Scr::Grid(l, r, c - 1) } else if r > 0 { Scr::Grid(l, r - 1, cols - 1) } else { Scr::Grid(l, r, c) },
            "right" => self.scr = if c + 1 < cols { Scr::Grid(l, r, c + 1) } else if r + 1 < rows { Scr::Grid(l, r + 1, 0) } else { Scr::Grid(l, r, c) },
            "up" => self.scr = Scr::Grid(l, r.saturating_sub(1), c),
            "down" => self.scr = Scr::Grid(l, (r + 1).min(rows - 1), c),
            "eq" if typed => {
                let nodes = self.ed.root.clone();
                match self.work(&nodes).and_then(Val::real) {
                    Ok(v) => {
                        self.set_cell(l, r, c, v);
                        self.ed = Editor::default();
                        let rows = self.grid(l).1;
                        self.scr = if matches!(l, List::Stat | List::Dist) { Scr::Grid(l, (r + 1).min(rows - 1), c) } else if c + 1 < cols { Scr::Grid(l, r, c + 1) } else if r + 1 < rows { Scr::Grid(l, r + 1, 0) } else { Scr::Grid(l, r, c) };
                    }
                    Err(e) => self.fail(e),
                }
            }
            "eq" => match l {
                List::Coef => self.solve_grid(),
                List::Dist if self.dist_list.as_ref().is_some_and(|d| !d.0.is_empty()) => self.scr = Scr::Ask(Ask::Dist(0)),
                List::Mat(_) | List::Vct(_) => self.scr = if c + 1 < cols { Scr::Grid(l, r, c + 1) } else if r + 1 < rows { Scr::Grid(l, r + 1, 0) } else { Scr::Grid(l, r, c) },
                _ => {}
            },
            "del" if !typed => match l {
                List::Stat if r < self.stat.len() => {
                    self.stat.remove(r);
                }
                List::Dist if c == 0 => {
                    if let Some((x, p)) = &mut self.dist_list {
                        p.clear();
                        if r < x.len() {
                            x.remove(r);
                        }
                        self.xs = x.clone();
                    }
                }
                _ => {}
            },
            // a result matrix goes on into the next calculation
            _ if fixed && matches!(l, List::Mat(_) | List::Vct(_)) => {
                self.edit(a);
            }
            _ if fixed => {}
            _ => {
                self.edit(a);
            }
        }
    }
    fn solve_grid(&mut self) {
        let res = match self.mode {
            Mode::Eqn(k) if k < 3 => simultaneous(&self.coef).map(|s| match s {
                Linear::Unique(v) => Scr::Answers(v.into_iter().zip(["X=", "Y=", "Z="]).map(|(v, n)| (n.to_string(), Val::R(v))).collect(), 0, View::default()),
                Linear::NoSolution => Scr::Ineq(Rich::Empty, text("No−Solution")),
                Linear::Infinite => Scr::Ineq(Rich::Empty, text("Infinite Sol")),
            }),
            Mode::Ineq(_, op) => inequality(&self.coef[0], op).map(|r| self.ranges(&r, op)),
            _ => polynomial(&self.coef[0]).map(|p| {
                let one = p.roots.len() == 1;
                let mut list: Vec<(String, Val)> = p.roots.into_iter().enumerate().map(|(i, r)| (if one { "X=".into() } else { format!("X{}=", ["₁", "₂", "₃"][i.min(2)]) }, r)).collect();
                if let Some((x, y, min)) = p.vertex {
                    let kind = if min { "Minimum" } else { "Maximum" };
                    list.push((format!("X−Value {kind}="), Val::R(x)));
                    list.push((format!("Y−Value {kind}="), Val::R(y)));
                }
                Scr::Answers(list, 0, View::default())
            }),
        };
        match res {
            Ok(s) => self.scr = s,
            Err(e) => self.fail(e),
        }
    }
    /// The solution of an inequality: its form with letters, and with numbers
    fn ranges(&self, r: &[(Option<Num>, Option<Num>)], op: &str) -> Scr {
        if r.is_empty() {
            return Scr::Ineq(Rich::Empty, text("No−Solution"));
        }
        if r == [(None, None)] {
            return Scr::Ineq(Rich::Empty, text("All Real Numbers"));
        }
        let sign = if op == ">" || op == "<" { "<" } else { "≤" };
        let set = self.shown_set();
        let (mut form, mut nums, mut letter) = (vec![], vec![], b'A');
        let mut end = |form: &mut Vec<Rich>, nums: &mut Vec<Rich>, n: &Num| {
            form.push(text((letter as char).to_string()));
            nums.push(real(n, &set, View::default()));
            letter += 1;
        };
        for (i, (lo, hi)) in r.iter().enumerate() {
            let both = |form: &mut Vec<Rich>, nums: &mut Vec<Rich>, s: &str| [form, nums].into_iter().for_each(|v| v.push(text(s)));
            if i > 0 {
                both(&mut form, &mut nums, ",");
            }
            if let (Some(a), Some(b)) = (lo, hi) {
                if a == b {
                    both(&mut form, &mut nums, "X=");
                    end(&mut form, &mut nums, a);
                    continue;
                }
            }
            if let Some(a) = lo {
                end(&mut form, &mut nums, a);
                both(&mut form, &mut nums, sign);
            }
            both(&mut form, &mut nums, "X");
            if let Some(b) = hi {
                both(&mut form, &mut nums, sign);
                end(&mut form, &mut nums, b);
            }
        }
        Scr::Ineq(Rich::Row(form), Rich::Row(nums))
    }

    /* ---------- function tables ---------- */
    fn table_next(&mut self) {
        let i = self.table_g as usize;
        if self.ed.is_empty() && i == 0 {
            return self.fail(Err::Syntax);
        }
        self.fx[i] = self.ed.root.clone();
        // a mistake in the writing is found now, not in the table
        let mut env = self.env();
        env.vars.insert("x".into(), Val::R(Num::int(1)));
        if !self.fx[i].is_empty() && evaluate(&self.fx[i], &mut env) == Err(Err::Syntax) {
            return self.fail(Err::Syntax);
        }
        if i == 0 && self.set.table_g {
            self.table_g = true;
            self.ed = Editor::with(&self.fx[1]);
            self.ed.go(false);
            return;
        }
        self.table_g = i == 1 && !self.fx[1].is_empty();
        self.ed = Editor::default();
        self.scr = Scr::Ask(Ask::Range(0));
    }
    fn fill_table(&mut self) {
        let [a, b, s] = self.range.clone();
        if s.v == 0.0 || (b.v - a.v) / s.v < 0.0 {
            return self.fail(Err::Math);
        }
        let n = ((b.v - a.v) / s.v + 1e-9).floor() + 1.0;
        if n > if self.set.table_g { 30.0 } else { 45.0 } {
            self.home();
            return self.fail(Err::Memory);
        }
        self.table.clear();
        for i in 0..n as i64 {
            let Ok(x) = Num::int(i).mul(&s).and_then(|d| a.add(&d)) else { break };
            let mut y = [None, None];
            for (y, f) in y.iter_mut().zip(&self.fx) {
                if !f.is_empty() {
                    let mut env = self.env();
                    env.vars.insert("x".into(), Val::R(x.clone()));
                    *y = evaluate(f, &mut env).and_then(Val::real).ok().map(|v| v.v);
                }
            }
            self.table.push((x, y));
        }
        self.scr = Scr::Grid(List::Table, 0, 0);
    }

    /* ---------- the signs above the dots ---------- */
    pub fn signs(&self) -> Vec<&'static str> {
        let mut v = vec![];
        if self.shift {
            v.push("S");
        }
        if self.alpha {
            v.push("A");
        }
        let (up, down) = match &self.scr {
            Scr::Menu(m, p) => (*p > 0, *p + 1 < self.menu(m).pages.len()),
            Scr::Answers(l, i, _) => (*i > 0, *i + 1 < l.len()),
            Scr::Calc => match self.hpos {
                Some(i) => (i > 0, i + 1 < self.hist.len()),
                None => (!self.hist.is_empty(), false),
            },
            Scr::Ask(Ask::Vars(..)) | Scr::Solved(..) => (!self.hist.is_empty(), false),
            _ => (false, false),
        };
        v.extend(down.then_some("▼"));
        v.extend(up.then_some("▲"));
        if matches!(self.scr, Scr::Menu(..) | Scr::Reset(..) | Scr::ClearStat(_) | Scr::Number(..) | Scr::Contrast) {
            return v;
        }
        if matches!(self.vars.get("M"), Some(x) if *x != Val::R(Num::int(0))) {
            v.push("M");
        }
        match self.hold {
            Some(Hold::Sto) => v.push("STO"),
            Some(Hold::Rcl) => v.push("RCL"),
            None => {}
        }
        match self.mode {
            Mode::Stat => v.push("STAT"),
            Mode::Cmplx => v.push("CMPLX"),
            Mode::Matrix => v.push("MAT"),
            Mode::Vector => v.push("VCT"),
            Mode::Base => return v,
            _ => {}
        }
        v.push(match self.set.angle { Angle::Deg => "D", Angle::Rad => "R", Angle::Gra => "G" });
        match self.set.fmt {
            Fmt::Fix(_) => v.push("FIX"),
            Fmt::Sci(_) => v.push("SCI"),
            _ => {}
        }
        if !self.line() {
            v.push("Math");
        }
        if self.result.is_some() && !self.pending.is_empty() {
            v.push("Disp");
        }
        v
    }
}
/// S⇔D: exact, then repeating decimals, then rounded
fn next_view(out: &Out, v: View, set: &Settings) -> View {
    let Out::Val(Val::R(n)) = out else { return View { decimal: !v.decimal, ..View::default() } };
    let bar = recurring(n, set).is_some();
    match (v.decimal && v.eng.is_none(), v.rounded || !bar) {
        (false, _) => View { decimal: true, ..View::default() },
        (true, false) => View { decimal: true, rounded: true, ..View::default() },
        _ => View::default(),
    }
}
