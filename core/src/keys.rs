//! The keypad: what is written on each key and what it does.
pub struct Key {
    pub id: &'static str,
    /// writing on the key
    pub label: &'static str,
    pub main: &'static str,
    /// (action, writing) after SHIFT
    pub shift: (&'static str, &'static str),
    /// (action, writing) after ALPHA
    pub alpha: (&'static str, &'static str),
}
const N: (&str, &str) = ("", "");
const fn k(id: &'static str, label: &'static str, main: &'static str, shift: (&'static str, &'static str), alpha: (&'static str, &'static str)) -> Key {
    Key { id, label, main, shift, alpha }
}
#[rustfmt::skip]
pub const KEYS: [Key; 50] = [
    k("shift", "SHIFT", "", N, N), k("alpha", "ALPHA", "", N, N), k("mode", "MODE", "mode", ("setup", "SETUP"), N), k("on", "ON", "on", N, N),
    k("up", "▲", "up", N, N), k("down", "▼", "down", N, N), k("left", "◀", "left", N, N), k("right", "▶", "right", N, N),
    k("calc", "CALC", "calc", ("solve", "SOLVE"), ("=", "=")), k("integral", "∫", "int", ("deriv", "d/dx"), (":", ":")), k("inv", "x⁻¹", "⁻¹", ("!", "x!"), N), k("logk", "log□", "logb", ("sum", "Σ"), ("prod", "Π")),
    k("frac", "□/□", "frac", ("mixed", "□□/□"), ("÷R", "÷R")), k("sqrt", "√□", "sqrt", ("cbrt", "³√□"), ("recur", "□̇")), k("square", "x²", "²", ("³", "x³"), N), k("powk", "x^□", "pow", ("root", "□√□"), N), k("log10", "log", "log(", ("pow10", "10^□"), N), k("ln", "ln", "ln(", ("epow", "e^□"), N),
    k("neg", "(−)", "neg", ("∠", "∠"), ("A", "A")), k("dms", "°'\"", "°", ("fact", "FACT"), ("B", "B")), k("hyp", "hyp", "hyp", ("abs", "Abs"), ("C", "C")), k("sin", "sin", "sin(", ("sin⁻¹(", "sin⁻¹"), ("D", "D")), k("cos", "cos", "cos(", ("cos⁻¹(", "cos⁻¹"), ("E", "E")), k("tan", "tan", "tan(", ("tan⁻¹(", "tan⁻¹"), ("F", "F")),
    k("rcl", "RCL", "rcl", ("sto", "STO"), N), k("eng", "ENG", "eng", ("engback", "←"), ("i", "i")), k("lparen", "(", "(", ("%", "%"), N), k("rparen", ")", ")", (",", ","), ("x", "X")), k("sd", "S⇔D", "sd", ("abc", "a b/c⇔d/c"), ("y", "Y")), k("mplus", "M+", "m+", ("m−", "M−"), ("M", "M")),
    k("7", "7", "7", ("const", "CONST"), N), k("8", "8", "8", ("conv", "CONV"), N), k("9", "9", "9", ("clr", "CLR"), N), k("del", "DEL", "del", ("ins", "INS"), N), k("ac", "AC", "ac", ("off", "OFF"), N),
    k("4", "4", "4", ("matrix", "MATRIX"), N), k("5", "5", "5", ("vector", "VECTOR"), N), k("6", "6", "6", ("verify", "VERIFY"), N), k("times", "×", "×", ("nPr", "nPr"), ("GCD(", "GCD")), k("divide", "÷", "÷", ("nCr", "nCr"), ("LCM(", "LCM")),
    k("1", "1", "1", ("stat", "STAT/DIST"), N), k("2", "2", "2", ("cmplx", "CMPLX"), N), k("3", "3", "3", ("base", "BASE"), N), k("plus", "+", "+", ("Pol(", "Pol"), ("Int(", "Int")), k("minus", "−", "−", ("Rec(", "Rec"), ("Intg(", "Intg")),
    k("0", "0", "0", ("Rnd(", "Rnd"), N), k("dot", ".", ".", ("Ran#", "Ran#"), ("RanInt#(", "RanInt")), k("exp", "×10^x", "×10", ("π", "π"), ("e", "e")), k("ans", "Ans", "Ans", ("drg", "DRG▸"), ("PreAns", "PreAns")), k("eq", "=", "eq", ("eq", ""), N),
];
pub fn key(id: &str) -> Option<&'static Key> {
    KEYS.iter().find(|k| k.id == id)
}
