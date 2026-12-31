#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Radix { Hex, Dec, Oct, Bin }
impl Radix {
    pub fn label(self) -> &'static str { match self { Self::Hex => "HEX", Self::Dec => "DEC", Self::Oct => "OCT", Self::Bin => "BIN" } }
    pub fn base(self) -> u32 { match self { Self::Hex => 16, Self::Dec => 10, Self::Oct => 8, Self::Bin => 2 } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntOp { Add, Sub, Mul, Div, Mod, And, Or, Xor, Nand, Nor, Xnor, Left, Right, LogicalRight }

#[derive(Debug)]
pub struct Programmer {
    pub value: u64,
    pub bits: u32,
    pub radix: Radix,
    pub error: Option<&'static str>,
    pub memory: Vec<u64>,
    pending: Option<(u64, IntOp)>,
    fresh: bool,
}
impl Default for Programmer {
    fn default() -> Self { Self { value: 0, bits: 64, radix: Radix::Dec, error: None, memory: vec![], pending: None, fresh: true } }
}
impl Programmer {
    pub fn mask(&self) -> u64 { if self.bits == 64 { u64::MAX } else { (1u64 << self.bits) - 1 } }
    pub fn signed(&self, v: u64) -> i64 {
        let n = 64 - self.bits;
        ((v << n) as i64) >> n
    }
    pub fn format(&self, radix: Radix) -> String {
        match radix { Radix::Hex => format!("{:X}", self.value), Radix::Dec => self.signed(self.value).to_string(), Radix::Oct => format!("{:o}", self.value), Radix::Bin => format!("{:b}", self.value) }
    }
    pub fn width(&mut self, bits: u32) {
        if ![8,16,32,64].contains(&bits) { return; }
        let old = self.signed(self.value);
        self.bits = bits;
        self.value = old as u64 & self.mask();
        self.pending = None;
        self.error = None;
    }
    pub fn input(&mut self, c: char) {
        let Some(digit) = c.to_digit(self.radix.base()) else { return; };
        if self.error.is_some() { self.clear(); }
        let start = if self.fresh { 0 } else { self.value };
        let value = u128::from(start) * u128::from(self.radix.base()) + u128::from(digit);
        if value <= u128::from(self.mask()) {
            self.value = value as u64;
            self.fresh = false;
        }
    }
    pub fn clear(&mut self) { self.value = 0; self.pending = None; self.error = None; self.fresh = true; }
    pub fn backspace(&mut self) { if self.error.is_some() { self.clear(); } else { self.value /= u64::from(self.radix.base()); self.fresh = false; } }
    pub fn toggle(&mut self, bit: u32) { if bit < self.bits { self.value ^= 1u64 << bit; self.error = None; self.fresh = false; } }
    pub fn not(&mut self) { self.value = !self.value & self.mask(); self.fresh = false; }
    pub fn negate(&mut self) { self.value = self.value.wrapping_neg() & self.mask(); self.fresh = false; }
    pub fn operator(&mut self, op: IntOp) {
        if self.error.is_some() { return; }
        if self.pending.is_some() && !self.fresh { self.equals(); }
        if self.error.is_none() { self.pending = Some((self.value, op)); self.fresh = true; }
    }
    pub fn equals(&mut self) {
        let Some((a, op)) = self.pending.take() else { return; };
        let b = self.value;
        let r = match op {
            IntOp::Add => a.wrapping_add(b), IntOp::Sub => a.wrapping_sub(b), IntOp::Mul => a.wrapping_mul(b),
            IntOp::Div | IntOp::Mod => {
                if b == 0 { self.error = Some("Cannot divide by zero"); self.fresh = true; return; }
                let (a,b) = (self.signed(a), self.signed(b));
                if op == IntOp::Div { a.wrapping_div(b) as u64 } else { a.wrapping_rem(b) as u64 }
            }
            IntOp::And => a & b, IntOp::Or => a | b, IntOp::Xor => a ^ b,
            IntOp::Nand => !(a & b), IntOp::Nor => !(a | b), IntOp::Xnor => !(a ^ b),
            IntOp::Left => if b >= u64::from(self.bits) { 0 } else { a << b },
            IntOp::Right => if b >= u64::from(self.bits) { if self.signed(a) < 0 { u64::MAX } else { 0 } } else { (self.signed(a) >> b) as u64 },
            IntOp::LogicalRight => if b >= u64::from(self.bits) { 0 } else { a >> b },
        };
        self.value = r & self.mask();
        self.fresh = true;
    }
    pub fn recall(&mut self, value: u64) {
        self.value = value & self.mask();
        self.error = None;
        self.fresh = false;
    }
    pub fn memory_action(&mut self, label: &str) {
        match label {
            "MC" => self.memory.clear(),
            "MR" => if let Some(v) = self.memory.last() { self.value = *v & self.mask(); self.fresh = false; },
            "MS" => { if self.memory.len() == 100 { self.memory.remove(0); } self.memory.push(self.value); },
            _ => {}
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn programmer_word_and_bits() {
        let mut p = Programmer::default(); p.width(8); p.radix = Radix::Hex;
        p.input('F'); p.input('F'); assert_eq!(p.format(Radix::Dec), "-1");
        p.toggle(0); assert_eq!(p.format(Radix::Hex), "FE"); p.toggle(63);
        assert_eq!(p.format(Radix::Hex), "FE"); p.width(16); assert_eq!(p.format(Radix::Hex), "FFFE");
    }
    #[test] fn programmer_wrap_and_shift() {
        let mut p = Programmer::default(); p.width(8); p.radix = Radix::Hex;
        p.input('F'); p.input('F'); p.operator(IntOp::Add); p.input('1'); p.equals(); assert_eq!(p.value, 0);
        p.input('1'); p.operator(IntOp::Left); p.input('8'); p.equals(); assert_eq!(p.value, 0);
    }
}
