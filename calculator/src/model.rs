use crate::math::{evaluate, fmt};
pub const STD_ROWS: [[&str; 4]; 6] = [
    ["%", "CE", "C", "⌫"],
    ["1/x", "x²", "²√x", "÷"],
    ["7", "8", "9", "×"],
    ["4", "5", "6", "−"],
    ["1", "2", "3", "+"],
    ["+/−", "0", ",", "="],
];

pub const SCI_ROWS: [[&str; 5]; 7] = [
    ["tan", "π", "e", "C", "⌫"],
    ["x²", "1/x", "|x|", "exp", "mod"],
    ["²√x", "(", ")", "n!", "÷"],
    ["xʸ", "7", "8", "9", "×"],
    ["10ˣ", "4", "5", "6", "−"],
    ["log", "1", "2", "3", "+"],
    ["ln", "+/−", "0", ",", "="],
];

pub const PROG_ROWS: [[&str; 5]; 6] = [
    ["A", "≪", "≫", "AC", "⌫"],
    ["B", "AND", "OR", "%", "÷"],
    ["C", "7", "8", "9", "×"],
    ["D", "4", "5", "6", "−"],
    ["E", "1", "2", "3", "+"],
    ["F", "+/−", "0", "XOR", "="],
];

pub const GRAPH_ROWS: [[&str; 5]; 7] = [
    ["tan", "π", "e", "C", "⌫"],
    ["x²", "1/x", "|x|", "x", "sin"],
    ["²√x", "(", ")", "cos", "÷"],
    ["xʸ", "7", "8", "9", "×"],
    ["10ˣ", "4", "5", "6", "−"],
    ["log", "1", "2", "3", "+"],
    ["ln", "↩", "0", ",", "⏎"],
];

pub const MONEY_ROWS: [[&str; 3]; 4] = [
    ["7", "8", "9"],
    ["4", "5", "6"],
    ["1", "2", "3"],
    ["+/−", "0", ","],
];

pub const CURRENCIES: [(&str, &str); 5] = [
    ("Danmark - Krone", "kr"),
    ("Europa - Euro", "€"),
    ("USA - Dollar", "$"),
    ("Sverige - Krona", "kr"),
    ("Norge - Krone", "kr"),
];

pub const PRIMARY_MODES: [(&str, &str); 5] = [
    ("Standard", "icon-standard"),
    ("Videnskabelig", "icon-science"),
    ("Grafisk afbildning", "icon-graph"),
    ("Programmør", "icon-code"),
    ("Datoberegning", "icon-date"),
];

pub const CONVERTER_MODES: [(&str, &str); 13] = [
    ("Valuta", "icon-currency"),
    ("Rumfang", "icon-volume"),
    ("Længde", "icon-length"),
    ("Vægt og masse", "icon-weight"),
    ("Temperatur", "icon-temperature"),
    ("Energi", "icon-energy"),
    ("Areal", "icon-area"),
    ("Hastighed", "icon-speed"),
    ("Tid", "icon-time"),
    ("Strøm", "icon-current"),
    ("Data", "icon-data"),
    ("Tryk", "icon-pressure"),
    ("Vinkel", "icon-angle"),
];

pub const CONVERTER_UNIT_GROUPS: [[(&str, &str, f64); 6]; 12] = [
    [
        ("Milliliter", "ml", 0.001),
        ("Centiliter", "cl", 0.01),
        ("Liter", "L", 1.0),
        ("Kubikmeter", "m³", 1000.0),
        ("USA - Gallon", "gal", 3.785411784),
        ("Pint", "pt", 0.473176473),
    ],
    [
        ("Millimeter", "mm", 0.001),
        ("Centimeter", "cm", 0.01),
        ("Meter", "m", 1.0),
        ("Kilometer", "km", 1000.0),
        ("Tomme", "in", 0.0254),
        ("Fod", "ft", 0.3048),
    ],
    [
        ("Milligram", "mg", 0.000001),
        ("Gram", "g", 0.001),
        ("Kilogram", "kg", 1.0),
        ("Ton", "t", 1000.0),
        ("Pund", "lb", 0.45359237),
        ("Ounce", "oz", 0.028349523125),
    ],
    [
        ("Celsius", "°C", 1.0),
        ("Fahrenheit", "°F", 1.0),
        ("Kelvin", "K", 1.0),
        ("Rankine", "°R", 1.0),
        ("Réaumur", "°Ré", 1.0),
        ("Delisle", "°De", 1.0),
    ],
    [
        ("Joule", "J", 1.0),
        ("Kilojoule", "kJ", 1000.0),
        ("Kalorie", "cal", 4.184),
        ("Kilokalorie", "kcal", 4184.0),
        ("Watt-time", "Wh", 3600.0),
        ("Kilowatt-time", "kWh", 3600000.0),
    ],
    [
        ("Kvadratcentimeter", "cm²", 0.0001),
        ("Kvadratmeter", "m²", 1.0),
        ("Hektar", "ha", 10000.0),
        ("Kvadratkilometer", "km²", 1000000.0),
        ("Kvadratfod", "ft²", 0.09290304),
        ("Acre", "ac", 4046.8564224),
    ],
    [
        ("Meter pr. sekund", "m/s", 1.0),
        ("Kilometer i timen", "km/t", 0.2777777778),
        ("Mil i timen", "mph", 0.44704),
        ("Knob", "kn", 0.5144444444),
        ("Fod pr. sekund", "ft/s", 0.3048),
        ("Mach", "Ma", 340.29),
    ],
    [
        ("Sekund", "s", 1.0),
        ("Minut", "min", 60.0),
        ("Time", "t", 3600.0),
        ("Dag", "d", 86400.0),
        ("Uge", "uge", 604800.0),
        ("År", "år", 31557600.0),
    ],
    [
        ("Ampere", "A", 1.0),
        ("Milliampere", "mA", 0.001),
        ("Mikroampere", "µA", 0.000001),
        ("Kiloampere", "kA", 1000.0),
        ("Biot", "Bi", 10.0),
        ("Abampere", "abA", 10.0),
    ],
    [
        ("Byte", "B", 1.0),
        ("Kibibyte", "KiB", 1024.0),
        ("Mebibyte", "MiB", 1048576.0),
        ("Gibibyte", "GiB", 1073741824.0),
        ("Tebibyte", "TiB", 1099511627776.0),
        ("Bit", "bit", 0.125),
    ],
    [
        ("Pascal", "Pa", 1.0),
        ("Kilopascal", "kPa", 1000.0),
        ("Bar", "bar", 100000.0),
        ("PSI", "psi", 6894.757293168),
        ("Atmosfære", "atm", 101325.0),
        ("Torr", "Torr", 133.3223684211),
    ],
    [
        ("Grad", "°", 1.0),
        ("Radian", "rad", 57.29577951308232),
        ("Gradian", "gon", 0.9),
        ("Buesekund", "″", 1.0 / 3600.0),
        ("Bueminut", "′", 1.0 / 60.0),
        ("Omdrejning", "rev", 360.0),
    ],
];

#[derive(Default)]
pub struct Calc {
    pub input: String,
    pub history: Vec<(String, String)>,
    pub error: String,
    pub done: bool,
}

impl Calc {
    pub fn push(&mut self, s: &str) {
        self.error.clear();
        if self.done
            && (s.starts_with(|c: char| c.is_ascii_digit())
                || s == ","
                || s == "("
                || s == "π"
                || s == "e" || s.ends_with('('))
        {
            self.input.clear();
        }
        self.done = false;
        if self.input.len() + s.len() < 512 {
            self.input.push_str(s);
        }
    }

    fn clear_entry(&mut self) {
        self.error.clear();
        self.done = false;
        while self.input.ends_with(' ') {
            self.input.pop();
        }
        while let Some(ch) = self.input.chars().last() {
            if "+−×÷()^".contains(ch) || ch == ' ' { break; }
            self.input.pop();
        }
        while self.input.ends_with(' ') {
            self.input.pop();
        }
    }

    fn reciprocal(&mut self) {
        if !self.input.is_empty() {
            self.input = format!("1/({})", self.input);
            self.error.clear();
            self.done = false;
        }
    }

    pub fn action(&mut self, k: &str, degrees: bool) {
        match k {
            "C" => {
                self.input.clear();
                self.error.clear();
                self.done = false;
            }
            "CE" => self.clear_entry(),
            "⌫" => {
                self.input.pop();
                self.done = false;
                self.error.clear();
            }
            "=" => {
                if self.input.is_empty() {
                    return;
                }
                match evaluate(&self.input, 0.0, degrees) {
                    Ok(v) => {
                        let result = fmt(v);
                        self.history.push((self.input.clone(), result.clone()));
                        if self.history.len() > 100 {
                            self.history.remove(0);
                        }
                        self.input = result;
                        self.error.clear();
                        self.done = true;
                    }
                    Err(e) => {
                        self.error = e;
                        self.done = false;
                    }
                }
            }
            "+/−" | "±" => {
                if !self.input.is_empty() {
                    self.input = format!("−({})", self.input);
                    self.done = false;
                    self.error.clear();
                }
            }
            "1/x" => self.reciprocal(),
            "sin" | "cos" | "tan" | "ln" | "log" => self.push(&format!("{k}(")),
            "²√x" | "√x" => { if self.input.is_empty() { self.push("sqrt("); } else { self.input = format!("sqrt({})", self.input); self.action("=", degrees); } },
            "|x|" => self.push("abs("),
            "x²" => self.push("^2"),
            "xʸ" => self.push("^"),
            "10ˣ" => self.push("10^"),
            "exp" => self.push("e^"),
            "n!" => self.push("!"),
            "mod" => self.push(" mod "),
            _ => self.push(k),
        }
    }
}

pub struct Program {
    pub value: u64,
    pub base: u32,
    pub input: String,
    pending: Option<(u64, &'static str)>,
    fresh: bool,
    pub error: String,
}

impl Default for Program {
    fn default() -> Self {
        Self {
            value: 0,
            base: 10,
            input: "0".into(),
            pending: None,
            fresh: false,
            error: String::new(),
        }
    }
}

impl Program {
    pub fn repr(v: u64, b: u32) -> String {
        match b {
            16 => format!("{v:X}"),
            8 => format!("{v:o}"),
            2 => format!("{v:b}"),
            _ => v.to_string(),
        }
    }
    pub fn show(&mut self, v: u64) {
        self.value = v;
        self.input = Self::repr(v, self.base);
    }
    pub fn change(&mut self, b: u32) {
        self.base = b;
        self.input = Self::repr(self.value, b);
    }
    pub fn digit(&mut self, k: &str) {
        if k.chars().next().and_then(|c| c.to_digit(self.base)).is_none() {
            return;
        }
        self.error.clear();
        let mut s = if self.fresh || self.input == "0" {
            String::new()
        } else {
            self.input.clone()
        };
        s.push_str(k);
        match u64::from_str_radix(&s, self.base) {
            Ok(v) => {
                self.show(v);
                self.fresh = false;
            }
            Err(_) => self.error = "Tallet overstiger 64 bit".into(),
        }
    }
    fn finish(&mut self) {
        if let Some((a, op)) = self.pending.take() {
            let b = self.value;
            let v = match op {
                "AND" => a & b,
                "OR" => a | b,
                "XOR" => a ^ b,
                "<<" => {
                    if b < 64 { a << b } else { 0 }
                }
                ">>" => {
                    if b < 64 { a >> b } else { 0 }
                }
                "+" => a.wrapping_add(b),
                "−" => a.wrapping_sub(b),
                "×" => a.wrapping_mul(b),
                "÷" | "%" if b == 0 => { self.error = "Division med nul".into(); self.fresh = true; return; }
                "÷" => a / b,
                "%" => a % b,
                _ => b,
            };
            self.show(v);
            self.fresh = true;
        }
    }
    pub fn action(&mut self, k: &'static str) {
        match k {
            "AC" => {
                self.show(0);
                self.pending = None;
                self.fresh = false;
                self.error.clear();
            }
            "⌫" => {
                self.input.pop();
                let v = u64::from_str_radix(&self.input, self.base).unwrap_or(0);
                self.show(v);
                self.fresh = false;
            }
            "=" => self.finish(),
            "+/−" => { self.show(self.value.wrapping_neg()); self.fresh = true; }
            "AND" | "OR" | "XOR" | "+" | "−" | "×" | "÷" | "%" => {
                if self.pending.is_some() && !self.fresh { self.finish(); }
                self.pending = Some((self.value,k)); self.fresh = true;
            }
            "NOT" => { self.show(!self.value); self.fresh = true; }
            "≪" => {
                if self.pending.is_some() && !self.fresh {
                    self.finish();
                }
                self.pending = Some((self.value, "<<"));
                self.fresh = true;
            }
            "≫" => {
                if self.pending.is_some() && !self.fresh {
                    self.finish();
                }
                self.pending = Some((self.value, ">>"));
                self.fresh = true;
            }
            _ => self.digit(k),
        }
    }
}

#[derive(Clone)]
pub struct ConverterState {
    pub amount: String,
    pub from_idx: usize,
    pub to_idx: usize,
}

impl Default for ConverterState {
    fn default() -> Self {
        Self { amount: "0".into(), from_idx: 0, to_idx: 1 }
    }
}

pub fn number(s: &str) -> Option<f64> {
    s.trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
}

pub fn format_value(v: f64) -> String {
    if !v.is_finite() { return "—".into(); }
    if v == 0.0 { return "0".into(); }
    let s = if v.abs() >= 1e12 || (v != 0.0 && v.abs() < 1e-6) {
        format!("{v:.8e}")
    } else {
        format!("{v:.12}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    };
    s.replace('.', ",")
}

pub fn converter_value(group: usize, from_idx: usize, to_idx: usize, amount: f64) -> f64 {
    if group == 3 {
        let c = match from_idx {
            0 => amount,
            1 => (amount - 32.0) * 5.0 / 9.0,
            2 => amount - 273.15,
            3 => (amount - 491.67) * 5.0 / 9.0,
            4 => amount * 1.25,
            5 => 100.0 - amount * 2.0 / 3.0,
            _ => amount,
        };
        match to_idx {
            0 => c,
            1 => c * 9.0 / 5.0 + 32.0,
            2 => c + 273.15,
            3 => (c + 273.15) * 9.0 / 5.0,
            4 => c * 0.8,
            5 => (100.0 - c) * 3.0 / 2.0,
            _ => c,
        }
    } else {
        let from = CONVERTER_UNIT_GROUPS[group][from_idx].2;
        let to = CONVERTER_UNIT_GROUPS[group][to_idx].2;
        amount * from / to
    }
}


pub fn edit_amount(s: &mut String, key: &str) {
    match key {
        "CE" => *s = "0".into(),
        "⌫" => { s.pop(); if s.is_empty() || s == "-" { *s = "0".into(); } },
        "+/−" => { if s.starts_with('-') { s.remove(0); } else if s != "0" { s.insert(0, '-'); } },
        "," | "." => { if !s.contains(',') && !s.contains('.') { s.push(','); } },
        _ if key.len() == 1 && key.as_bytes()[0].is_ascii_digit() && s.len() < 30 => { if s == "0" { s.clear(); } s.push_str(key); },
        _ => {}
    }
}

// Gregorian calendar, independent of external date/time libraries.
pub fn days_from_date(s: &str) -> Option<i64> {
    let mut parts = s.split('-');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: i64 = parts.next()?.parse().ok()?;
    let d: i64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=9999).contains(&y) || !(1..=12).contains(&m) {return None;}
    let leap = y%4==0 && (y%100!=0 || y%400==0);
    let lengths = [31,if leap{29}else{28},31,30,31,30,31,31,30,31,30,31];
    if d<1 || d>lengths[(m-1) as usize] {return None;}
    let prev=y-1;
    Some(prev*365+prev/4-prev/100+prev/400+lengths[..(m-1) as usize].iter().sum::<i64>()+d-1)
}
pub fn date_from_days(days: i64) -> Option<String> {
    if days<0 || days>days_from_date("9999-12-31")? {return None;}
    let mut low=1i64; let mut high=10000i64;
    while low+1<high {let mid=(low+high)/2; if days_from_date(&format!("{mid:04}-01-01"))?<=days {low=mid;} else {high=mid;}}
    for m in (1..=12).rev() {let first=days_from_date(&format!("{low:04}-{m:02}-01"))?; if first<=days {return Some(format!("{low:04}-{m:02}-{:02}",days-first+1));}}
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn conversions() {
        assert!((converter_value(1,2,1,1.)-100.).abs()<1e-10);
        assert!((converter_value(3,0,1,-40.)+40.).abs()<1e-10);
        assert!((converter_value(3,2,0,273.15)).abs()<1e-10);
        assert!((converter_value(11,0,3,1.)-3600.).abs()<1e-8);
        for g in 0..12 {for a in 0..6 {for b in 0..6 {let v=converter_value(g,a,b,100.);assert!((converter_value(g,b,a,v)-100.).abs()<1e-7);}}}
    }
    #[test] fn dates() {let d=days_from_date("2024-02-29").unwrap();assert_eq!(date_from_days(d+1).as_deref(),Some("2024-03-01"));assert!(days_from_date("2025-02-29").is_none());assert_eq!(date_from_days(0).as_deref(),Some("0001-01-01"));}
    #[test] fn radix() {let mut p=Program::default();p.digit("9");p.change(16);p.digit("C");assert_eq!(p.value,156);p.change(2);assert_eq!(p.input,"10011100");}
    #[test] fn amount() {let mut s="0".to_string();edit_amount(&mut s,"7");edit_amount(&mut s,",");edit_amount(&mut s,"5");edit_amount(&mut s,"+/−");assert_eq!(number(&s),Some(-7.5));}
}
