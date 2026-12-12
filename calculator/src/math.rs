// A small expression parser: no external evaluation or scripting.
pub fn evaluate(s: &str, x: f64, degrees: bool) -> Result<f64, String> {
    let normalized = s.replace('×', "*").replace('÷', "/").replace('−', "-").replace(',', ".").replace('π', "pi").replace('²', "^2").replace('√', "sqrt");
    if normalized.len() > 1024 { return Err("Udtrykket er for langt".into()); }
    let mut p = Parser { s: normalized.as_bytes(), i: 0, x, degrees };
    let result = p.expr(0)?;
    p.ws();
    if p.i != p.s.len() { return Err("Ugyldigt udtryk".into()); }
    if !result.is_finite() { return Err("Resultatet er ikke defineret".into()); }
    Ok(result)
}
struct Parser<'a> { s: &'a [u8], i: usize, x: f64, degrees: bool }
impl Parser<'_> {
    fn ws(&mut self) { while self.s.get(self.i).is_some_and(|c| c.is_ascii_whitespace()) { self.i += 1; } }
    fn peek(&mut self) -> Option<u8> { self.ws(); self.s.get(self.i).copied() }
    fn eat(&mut self, c: u8) -> bool { if self.peek() == Some(c) { self.i += 1; true } else { false } }
    fn expr(&mut self, min: u8) -> Result<f64, String> {
        let mut a = if self.eat(b'-') { -self.expr(5)? } else if self.eat(b'+') { self.expr(5)? } else { self.atom()? };
        loop {
            let op = match self.peek() { Some(c) => c, None => break };
            if op == b'!' || op == b'%' {
                if 8 < min { break; }
                self.i += 1;
                a = if op == b'%' { a / 100.0 } else {
                    if !(0.0..=170.0).contains(&a) || a.fract() != 0.0 { return Err("Fakultet kræver et helt tal fra 0 til 170".into()); }
                    (1..=a as u64).fold(1.0, |v,n| v * n as f64)
                }; continue;
            }
            let implicit = op == b'(' || op.is_ascii_alphabetic();
            let is_mod = self.s.get(self.i..).is_some_and(|s| s.starts_with(b"mod"));
            let (l,r) = match op { b'+'|b'-'=>(1,2), b'*'|b'/'=>(3,4), b'^'=>(6,6), _ if implicit => (3,4), _=>break };
            if l < min { break; }
            if is_mod { self.i+=3; } else if !implicit { self.i+=1; }
            let b=self.expr(r)?;
            a = if is_mod { if b==0.0 { return Err("Division med nul".into()); } a % b } else if implicit { a*b } else { match op { b'+'=>a+b,b'-'=>a-b,b'*'=>a*b,b'/'=>{if b==0.0{return Err("Division med nul".into())} a/b},b'^'=>a.powf(b),_=>unreachable!() } };
        }
        Ok(a)
    }
    fn atom(&mut self) -> Result<f64,String> {
        if self.eat(b'(') { let a=self.expr(0)?; if !self.eat(b')') {return Err("Mangler en slutparentes".into())} return Ok(a); }
        let start=self.i;
        if self.peek().is_some_and(|c| c.is_ascii_digit()||c==b'.') {
            let start=self.i;
            while self.s.get(self.i).is_some_and(|c|c.is_ascii_digit()||*c==b'.'){self.i+=1;}
            // Scientific notation is only consumed if an exponent follows.
            if matches!(self.s.get(self.i),Some(b'e'|b'E')) {
                let mut j=self.i+1; if matches!(self.s.get(j),Some(b'+'|b'-')) { j+=1; }
                let digits=j; while self.s.get(j).is_some_and(|c|c.is_ascii_digit()){j+=1;}
                if j>digits { self.i=j; }
            }
            return std::str::from_utf8(&self.s[start..self.i]).unwrap_or("").parse().map_err(|_|"Ugyldigt tal".into());
        }
        let start = if self.i>start {self.i} else {start};
        while self.s.get(self.i).is_some_and(|c|c.is_ascii_alphabetic()){self.i+=1;}
        let name=std::str::from_utf8(&self.s[start..self.i]).unwrap_or("");
        match name { "pi"=>return Ok(std::f64::consts::PI),"e"=>return Ok(std::f64::consts::E),"x"=>return Ok(self.x),""=>return Err("Mangler et tal".into()),_=>{} }
        if !self.eat(b'('){return Err(format!("Mangler parentes efter {name}"))}
        let v=self.expr(0)?; if !self.eat(b')'){return Err("Mangler en slutparentes".into())}
        let angle=if self.degrees{v.to_radians()}else{v};
        Ok(match name {"sin"=>angle.sin(),"cos"=>angle.cos(),"tan"=>{if angle.cos().abs()<1e-14{return Err("Tangens er ikke defineret".into())} angle.tan()},"sqrt"=>v.sqrt(),"ln"=>v.ln(),"log"=>v.log10(),"abs"=>v.abs(),_=>return Err(format!("Ukendt funktion: {name}"))})
    }
}
pub fn fmt(v:f64)->String {
    if v==0.0 {return "0".into()}
    let a=v.abs();
    let s=if a>=1e14 || a<1e-9 {format!("{v:.10e}")} else {format!("{v:.12}").trim_end_matches('0').trim_end_matches('.').to_string()};
    s.replace('.',",")
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn precedence(){assert_eq!(evaluate("2+3×4",0.,true).unwrap(),14.);assert_eq!(evaluate("2^3^2",0.,true).unwrap(),512.);assert_eq!(evaluate("-2^2",0.,true).unwrap(),-4.);}
    #[test] fn scientific(){assert!((evaluate("sin(30)×8",0.,true).unwrap()-4.).abs()<1e-10);assert_eq!(evaluate("sqrt(81)+5!",0.,true).unwrap(),129.);assert_eq!(evaluate("9 mod 4",0.,true).unwrap(),1.);assert_eq!(evaluate("2(3+4)",0.,true).unwrap(),14.);}
    #[test] fn errors(){for s in ["1/0","sqrt(-1)","(1+2","x+","foo(2)"]{assert!(evaluate(s,0.,true).is_err(),"{s}");}}
    #[test] fn decimals(){assert_eq!(fmt(evaluate("19,95+5,05",0.,true).unwrap()),"25");assert_eq!(evaluate("x^2/4",4.,false).unwrap(),4.);}
}
