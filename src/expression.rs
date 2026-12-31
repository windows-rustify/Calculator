use crate::finite;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Angle { #[default] Degrees, Radians, Gradians }

impl Angle {
    fn radians(self, x: f64) -> f64 {
        match self { Self::Degrees => x.to_radians(), Self::Radians => x, Self::Gradians => x * std::f64::consts::PI / 200.0 }
    }
    fn from_radians(self, x: f64) -> f64 {
        match self { Self::Degrees => x.to_degrees(), Self::Radians => x, Self::Gradians => x * 200.0 / std::f64::consts::PI }
    }
}

pub fn evaluate(input: &str, x: f64, angle: Angle) -> Result<f64, &'static str> {
    if input.len() > 512 { return Err("Expression is too long"); }
    let clean = input.replace('×', "*").replace('÷', "/").replace('−', "-").replace('π', "pi");
    let expr = clean.trim().strip_prefix("y=").unwrap_or(clean.trim());
    let mut p = Parser { bytes: expr.as_bytes(), pos: 0, x, angle, depth: 0 };
    let value = p.sum()?;
    p.space();
    if p.pos != p.bytes.len() { return Err("Unexpected input"); }
    finite(value)
}

struct Parser<'a> { bytes: &'a [u8], pos: usize, x: f64, angle: Angle, depth: usize }

impl Parser<'_> {
    fn space(&mut self) {
        while self.bytes.get(self.pos).is_some_and(|b| b.is_ascii_whitespace()) { self.pos += 1; }
    }
    fn peek(&mut self) -> Option<u8> { self.space(); self.bytes.get(self.pos).copied() }
    fn eat(&mut self, byte: u8) -> bool {
        if self.peek() == Some(byte) { self.pos += 1; true } else { false }
    }
    fn sum(&mut self) -> Result<f64, &'static str> {
        let mut a = self.product()?;
        loop {
            if self.eat(b'+') { a = finite(a + self.product()?)?; }
            else if self.eat(b'-') { a = finite(a - self.product()?)?; }
            else { return Ok(a); }
        }
    }
    fn product(&mut self) -> Result<f64, &'static str> {
        let mut a = self.unary()?;
        loop {
            if self.eat(b'*') { a = finite(a * self.unary()?)?; }
            else if self.eat(b'/') {
                let b = self.unary()?; if b == 0.0 { return Err("Cannot divide by zero"); }
                a = finite(a / b)?;
            } else if self.eat(b'%') {
                let b = self.unary()?; if b == 0.0 { return Err("Cannot divide by zero"); }
                a = finite(a % b)?;
            } else if matches!(self.peek(), Some(b'(' | b'a'..=b'z' | b'A'..=b'Z')) {
                a = finite(a * self.unary()?)?;
            } else { return Ok(a); }
        }
    }
    fn unary(&mut self) -> Result<f64, &'static str> {
        if self.depth >= 64 { return Err("Expression nesting is too deep"); }
        self.depth += 1;
        let result = self.unary_inner();
        self.depth -= 1;
        result
    }
    fn unary_inner(&mut self) -> Result<f64, &'static str> {
        if self.eat(b'+') { return self.unary(); }
        if self.eat(b'-') { return finite(-self.unary()?); }
        let mut v = self.atom()?;
        while self.eat(b'!') {
            if !(0.0..=170.0).contains(&v) || v.fract() != 0.0 { return Err("Factorial requires an integer from 0 to 170"); }
            v = (1..=v as u32).fold(1.0, |a, b| a * f64::from(b));
        }
        if self.eat(b'^') { v = finite(v.powf(self.unary()?))?; }
        Ok(v)
    }
    fn atom(&mut self) -> Result<f64, &'static str> {
        if self.eat(b'(') {
            let v = self.sum()?;
            if !self.eat(b')') { return Err("Missing closing parenthesis"); }
            return Ok(v);
        }
        let start = self.pos;
        match self.peek() {
            Some(b'a'..=b'z' | b'A'..=b'Z') => {
                let start = self.pos;
                while self.bytes.get(self.pos).is_some_and(|b| b.is_ascii_alphabetic() || b.is_ascii_digit()) { self.pos += 1; }
                let name = std::str::from_utf8(&self.bytes[start..self.pos]).map_err(|_| "Invalid name")?;
                match name {
                    "pi" => return Ok(std::f64::consts::PI),
                    "e" => return Ok(std::f64::consts::E),
                    "x" => return Ok(self.x),
                    _ => {}
                }
                if !self.eat(b'(') { return Err("Expected function argument"); }
                let v = self.sum()?;
                if !self.eat(b')') { return Err("Missing closing parenthesis"); }
                let r = self.angle.radians(v);
                finite(match name {
                    "sin" => r.sin(), "cos" => r.cos(), "tan" => r.tan(),
                    "asin" => self.angle.from_radians(v.asin()), "acos" => self.angle.from_radians(v.acos()),
                    "atan" => self.angle.from_radians(v.atan()), "sinh" => v.sinh(), "cosh" => v.cosh(),
                    "tanh" => v.tanh(), "asinh" => v.asinh(), "acosh" => v.acosh(), "atanh" => v.atanh(),
                    "sqrt" => v.sqrt(), "cbrt" => v.cbrt(), "abs" => v.abs(), "exp" => v.exp(),
                    "ln" => v.ln(), "log" => v.log10(), "log2" => v.log2(), "floor" => v.floor(),
                    "ceil" => v.ceil(), "round" => v.round(), "trunc" => v.trunc(), "recip" => 1.0/v,
                    _ => return Err("Unknown function"),
                })
            }
            Some(b'0'..=b'9' | b'.') => {
                let start = self.pos;
                while self.bytes.get(self.pos).is_some_and(|b| b.is_ascii_digit() || *b == b'.') { self.pos += 1; }
                if matches!(self.bytes.get(self.pos), Some(b'e' | b'E')) {
                    let exponent = self.pos;
                    self.pos += 1;
                    if matches!(self.bytes.get(self.pos), Some(b'+' | b'-')) { self.pos += 1; }
                    let digits = self.pos;
                    while self.bytes.get(self.pos).is_some_and(u8::is_ascii_digit) { self.pos += 1; }
                    if digits == self.pos { self.pos = exponent; }
                }
                let n = std::str::from_utf8(&self.bytes[start..self.pos]).map_err(|_| "Invalid number")?;
                finite(n.parse().map_err(|_| "Invalid number")?)
            }
            _ => { self.pos = start; Err("Expected a number or function") }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn val(s: &str) -> f64 { evaluate(s, 0.0, Angle::Degrees).unwrap() }
    #[test] fn expression_precedence() {
        assert_eq!(val("2+3*4"), 14.0);
        assert_eq!(val("(2+3)*4"), 20.0);
        assert_eq!(val("2^3^2"), 512.0);
        assert_eq!(val("-2^2"), -4.0);
        assert_eq!(val("5!"), 120.0);
        assert!((val("sin(30)") - 0.5).abs() < 1e-12);
    }
    #[test] fn expression_graph() {
        assert_eq!(evaluate("y=2x^2+1", 3.0, Angle::Radians), Ok(19.0));
        assert_eq!(val("2(3+4)"), 14.0);
    }
    #[test] fn expression_malformed() {
        for input in ["", "1/0", "sqrt(-1)", "2+)", "1..2", "unknown(1)", "171!", "x=1", "😀", "2^999"] {
            assert!(evaluate(input, 0.0, Angle::Radians).is_err(), "{input}");
        }
        for input in ["-".repeat(200), "(".repeat(100) + &")".repeat(100), "1".repeat(513)] {
            assert!(evaluate(&input, 0.0, Angle::Radians).is_err());
        }
    }
}
