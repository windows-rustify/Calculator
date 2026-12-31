use crate::{finite, number};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op { Add, Sub, Mul, Div }

impl Op {
    pub fn label(self) -> &'static str {
        match self { Self::Add => "+", Self::Sub => "−", Self::Mul => "×", Self::Div => "÷" }
    }
    fn apply(self, a: f64, b: f64) -> Result<f64, &'static str> {
        if self == Self::Div && b == 0.0 { return Err("Cannot divide by zero"); }
        finite(match self { Self::Add => a+b, Self::Sub => a-b, Self::Mul => a*b, Self::Div => a/b })
    }
}

#[derive(Debug)]
pub struct Standard {
    pub display: String,
    pub expression: String,
    pub history: Vec<(String, String)>,
    pub memory: Vec<f64>,
    pub error: Option<&'static str>,
    value: f64,
    pending: Option<(f64, Op)>,
    repeat: Option<(Op, f64)>,
    fresh: bool,
    replace_input: bool,
}

impl Default for Standard {
    fn default() -> Self {
        Self { display: "0".into(), expression: String::new(), history: vec![], memory: vec![],
            error: None, value: 0.0, pending: None, repeat: None, fresh: true, replace_input: false }
    }
}

impl Standard {
    fn current(&self) -> f64 { self.value }
    fn set(&mut self, result: Result<f64, &'static str>) {
        self.fresh = true;
        self.replace_input = true;
        match result {
            Ok(v) => { self.error = None; self.value = v; self.display = number(v); }
            Err(message) => { self.error = Some(message); self.display = message.into(); self.pending = None; self.repeat = None; }
        }
    }
    fn read_display(&mut self) {
        if let Ok(v) = self.display.parse::<f64>() { self.value = v; }
    }
    pub fn input(&mut self, c: char) {
        if !c.is_ascii_digit() && c != '.' { return; }
        if self.error.is_some() { self.clear(); }
        if self.fresh || self.replace_input {
            self.replace_input = false;
            self.display = "0".into();
            self.fresh = false;
            self.repeat = None;
            if self.pending.is_none() { self.expression.clear(); }
        }
        if self.display.len() >= 18 || (c == '.' && self.display.contains('.')) { return; }
        if self.display == "0" && c != '.' { self.display.clear(); }
        self.display.push(c);
        self.read_display();
    }
    pub fn clear(&mut self) {
        self.clear_entry();
        self.pending = None;
        self.repeat = None;
        self.expression.clear();
        self.fresh = true;
    }
    pub fn clear_entry(&mut self) {
        self.display = "0".into();
        self.value = 0.0;
        self.error = None;
        self.fresh = false;
        self.replace_input = false;
    }
    pub fn backspace(&mut self) {
        if self.error.is_some() { self.clear(); return; }
        if self.fresh || self.replace_input { return; }
        self.display.pop();
        if self.display.is_empty() || self.display == "-" { self.display = "0".into(); }
        self.read_display();
    }
    pub fn operator(&mut self, op: Op) {
        if self.error.is_some() { return; }
        if let Some((left, previous)) = self.pending {
            if !self.fresh {
                self.set(previous.apply(left, self.current()));
                if self.error.is_some() { return; }
            }
        }
        self.pending = Some((self.current(), op));
        self.repeat = None;
        self.expression = format!("{} {}", number(self.current()), op.label());
        self.fresh = true;
    }
    pub fn equals(&mut self) {
        if self.error.is_some() { return; }
        let pair = self.pending.take().map(|(a, op)| (a, op, self.current()))
            .or_else(|| self.repeat.map(|(op, b)| (self.current(), op, b)));
        if let Some((a, op, b)) = pair {
            self.expression = format!("{} {} {} =", number(a), op.label(), number(b));
            self.set(op.apply(a, b));
            if self.error.is_none() {
                self.repeat = Some((op, b));
                self.history.push((self.expression.clone(), self.display.clone()));
                if self.history.len() > 100 { self.history.remove(0); }
            }
        }
    }
    pub fn unary(&mut self, key: &str) {
        if self.error.is_some() { return; }
        let v = self.current();
        let result = match key {
            "+/−" => Ok(-v),
            "%" => Ok(match self.pending {
                Some((a, Op::Add | Op::Sub)) => a * v / 100.0,
                _ => v / 100.0,
            }),
            "1/x" if v != 0.0 => finite(1.0 / v),
            "1/x" => Err("Cannot divide by zero"),
            "x²" => finite(v * v),
            "√x" if v >= 0.0 => finite(v.sqrt()),
            "√x" => Err("Invalid input"),
            _ => return,
        };
        self.set(result.and_then(finite));
        // A unary result is an entered operand, not a request to replace the pending operator.
        self.fresh = false;
        self.replace_input = key != "+/−";
        self.repeat = None;
    }
    pub fn recall(&mut self, v: f64) {
        self.set(finite(v));
        self.fresh = false;
    }
    pub fn memory_action(&mut self, key: &str) {
        if key == "MC" { self.memory.clear(); return; }
        if self.error.is_some() { return; }
        let v = self.current();
        match key {
            "MR" => { if let Some(x) = self.memory.last().copied() { self.recall(x); } }
            "MS" => { if self.memory.len() == 100 { self.memory.remove(0); } self.memory.push(v); }
            "M+" | "M−" => {
                let delta = if key == "M+" { v } else { -v };
                if let Some(last) = self.memory.last_mut() {
                    if let Ok(next) = finite(*last + delta) { *last = next; }
                } else { self.memory.push(delta); }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn standard_chain_and_repeat() {
        let mut c = Standard::default();
        c.input('2'); c.operator(Op::Add); c.input('3'); c.operator(Op::Mul);
        c.input('4'); c.equals(); assert_eq!(c.display, "20");
        c.equals(); assert_eq!(c.display, "80");
    }
    #[test]
    fn standard_percent_and_error_recovery() {
        let mut c = Standard::default();
        for x in "200".chars() { c.input(x); }
        c.operator(Op::Add); for x in "10".chars() { c.input(x); }
        c.unary("%"); c.equals(); assert_eq!(c.display, "220");
        c.operator(Op::Div); c.input('0'); c.equals(); assert!(c.error.is_some());
        c.input('7'); assert_eq!(c.display, "7"); assert!(c.error.is_none());
    }
    #[test]
    fn memory_operations() {
        let mut c = Standard::default();
        c.input('3'); c.memory_action("MS"); c.input('4'); c.clear_entry();
        c.input('2'); c.memory_action("M+"); c.memory_action("MR");
        assert_eq!(c.display, "5"); c.memory_action("MC"); assert!(c.memory.is_empty());
    }
}
