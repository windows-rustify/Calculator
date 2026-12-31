//! UI-neutral calculator state and commands. Native controls send typed actions.
use crate::{
    conversion::{self, Category, CATEGORIES},
    date, expression::{self, Angle},
    graph::{Graph, Point},
    number,
    programmer::{IntOp, Programmer, Radix},
    standard::{Op, Standard},
};
use chrono::Local;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode { Standard, Scientific, Graphing, Programmer, Date, Convert, Currency }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme { System, Light, Dark }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel { None, History, Memory }

pub const MODE_LABELS: [&str; 19] = [
    "Standard", "Scientific", "Graphing", "Programmer", "Date calculation", "Currency",
    "Volume", "Length", "Weight and mass", "Temperature", "Energy", "Area", "Speed",
    "Time", "Power", "Data", "Pressure", "Angle", "Fuel economy",
];

#[derive(Clone, Debug)]
pub enum Command {
    Noop,
    SelectMode(usize),
    SelectTheme(usize),
    TogglePanel(Panel),
    Key(String),
    Memory(String),
    ClearHistory,
    HistoryRecall(usize),
    MemoryRecall(usize),
    MemoryRemove(usize),
    ScientificText(String),
    Angle(usize),
    ToggleNotation,
    ToggleScientificSecond,
    Radix(Radix),
    Word(u32),
    BitsView(bool),
    Bit(u32),
    GraphAdd,
    GraphRemove(usize),
    GraphEdit(usize, String),
    GraphZoom(f64),
    GraphPan(f64, f64),
    GraphReset,
    GraphPointer(bool),
    GraphCursor(Option<Point>),
    DateMode(bool),
    Subtract(bool),
    DateFrom(String),
    DateTo(String),
    Years(String),
    Months(String),
    Days(String),
    UnitFrom(usize),
    UnitTo(usize),
    ConversionText(String),
    SwapUnits,
}

pub struct Model {
    pub mode: Mode,
    pub theme: Theme,
    pub panel: Panel,
    pub standard: Standard,
    pub scientific: String,
    pub scientific_result: String,
    pub scientific_second: bool,
    scientific_dirty: bool,
    pub angle: Angle,
    pub notation: bool,
    pub scientific_history: Vec<(String, String)>,
    pub scientific_memory: Vec<String>,
    pub program: Programmer,
    pub bits_view: bool,
    pub graph: Graph,
    pub graph_pointer: bool,
    pub date_from: String,
    pub date_to: String,
    pub date_offset: bool,
    pub subtract: bool,
    pub years: String,
    pub months: String,
    pub days: String,
    pub category: Category,
    pub unit_from: usize,
    pub unit_to: usize,
    pub conversion_input: String,
}

impl Default for Model {
    fn default() -> Self {
        let today = Local::now().date_naive().to_string();
        Self {
            mode: Mode::Standard, theme: Theme::System, panel: Panel::None,
            standard: Standard::default(), scientific: String::new(), scientific_result: "0".into(), scientific_second: false, scientific_dirty: false,
            angle: Angle::Degrees, notation: false, scientific_history: vec![], scientific_memory: vec![],
            program: Programmer::default(), bits_view: false, graph: Graph::default(), graph_pointer: false,
            date_from: today.clone(), date_to: today, date_offset: false, subtract: false,
            years: "0".into(), months: "0".into(), days: "0".into(),
            category: Category::Length, unit_from: 4, unit_to: 5, conversion_input: "1".into(),
        }
    }
}

// Truncate on a UTF-8 character boundary, not in the middle of one.
pub(crate) fn bounded_text(text: &str, max_bytes: usize) -> String {
    let mut end = text.len().min(max_bytes);
    while !text.is_char_boundary(end) { end -= 1; }
    text[..end].to_owned()
}

fn append(text: &mut String, token: &str, limit: usize) {
    if text.len().saturating_add(token.len()) <= limit { text.push_str(token); }
}

// Find the active operand within the current group, skipping unary signs and
// scientific exponent signs. Keep a power expression together for unary keys.
fn scientific_operand_start(input: &str) -> usize {
    let mut starts = vec![0usize];
    let mut expects_operand = true;
    for (i, ch) in input.char_indices() {
        match ch {
            '(' => { starts.push(i + 1); expects_operand = true; }
            ')' => { if starts.len() > 1 { starts.pop(); } expects_operand = false; }
            '+' | '-' | '−' => {
                let bytes = input.as_bytes();
                let exponent_sign = i >= 2 && matches!(bytes[i - 1], b'e' | b'E')
                    && (bytes[i - 2].is_ascii_digit() || bytes[i - 2] == b'.');
                if !expects_operand && !exponent_sign {
                    if let Some(start) = starts.last_mut() { *start = i + ch.len_utf8(); }
                }
                expects_operand = true;
            }
            '*' | '×' | '/' | '÷' | '%' => {
                if let Some(start) = starts.last_mut() { *start = i + ch.len_utf8(); }
                expects_operand = true;
            }
            '^' => expects_operand = true,
            c if c.is_whitespace() => {}
            _ => expects_operand = false,
        }
    }
    starts.last().copied().unwrap_or(0)
}

fn scientific_wrap(operand: &str, prefix: &str, suffix: &str, allow_prefix: bool) -> Option<String> {
    if operand.is_empty() {
        return allow_prefix.then(|| prefix.to_owned());
    }
    // No wrapping a partial operand or an arbitrary fragment into a new expression.
    // The existing bounded parser remains responsible for evaluating all math.
    if operand.chars().last().is_some_and(|c| matches!(c, '+' | '-' | '−' | '*' | '×' | '/' | '÷' | '^' | '%' | 'E' | '(')) { return None; }
    Some(format!("{prefix}{operand}{suffix}"))
}

impl Model {
    pub fn mode_index(&self) -> usize {
        match self.mode {
            Mode::Standard => 0,
            Mode::Scientific => 1,
            Mode::Graphing => 2,
            Mode::Programmer => 3,
            Mode::Date => 4,
            Mode::Currency => 5,
            Mode::Convert => 6 + CATEGORIES.iter().position(|cat| *cat == self.category).unwrap_or(0),
        }
    }

    fn select_mode(&mut self, index: usize) {
        let mode = match index {
            0 => Mode::Standard, 1 => Mode::Scientific, 2 => Mode::Graphing,
            3 => Mode::Programmer, 4 => Mode::Date, 5 => Mode::Currency,
            _ => {
                let Some(category) = CATEGORIES.get(index - 6).copied() else { return; };
                if category != self.category {
                    self.category = category;
                    self.unit_from = 0;
                    self.unit_to = 1;
                }
                Mode::Convert
            }
        };
        if self.mode != mode { self.panel = Panel::None; }
        self.mode = mode;
    }

    pub fn dispatch(&mut self, command: Command) {
        match command {
            Command::Noop => {}
            Command::SelectMode(index) => self.select_mode(index),
            Command::SelectTheme(index) => {
                self.theme = match index { 0 => Theme::System, 1 => Theme::Light, 2 => Theme::Dark, _ => self.theme };
            }
            Command::TogglePanel(panel) => self.panel = if self.panel == panel { Panel::None } else { panel },
            Command::Key(key) => match self.mode {
                Mode::Standard => self.standard_key(&key),
                Mode::Scientific => self.scientific_key(&key),
                Mode::Programmer => self.programmer_key(&key),
                Mode::Convert => self.conversion_key(&key),
                _ => {}
            },
            Command::Memory(key) => self.memory_action(&key),
            Command::ClearHistory => match self.mode {
                Mode::Standard => self.standard.history.clear(),
                Mode::Scientific => self.scientific_history.clear(),
                _ => {}
            },
            Command::HistoryRecall(i) => match self.mode {
                Mode::Standard => {
                    if let Some(value) = self.standard.history.get(i).and_then(|(_, v)| v.parse().ok()) {
                        self.standard.recall(value);
                    }
                }
                Mode::Scientific => {
                    if let Some((expression, result)) = self.scientific_history.get(i) {
                        self.scientific = expression.clone();
                        self.scientific_result = result.clone();
                        self.scientific_dirty = false;
                    }
                }
                _ => {}
            },
            Command::MemoryRecall(i) => match self.mode {
                Mode::Standard => {
                    if let Some(value) = self.standard.memory.get(i).copied() { self.standard.recall(value); }
                }
                Mode::Scientific => {
                    if let Some(value) = self.scientific_memory.get(i).cloned() {
                        self.scientific_recall(&value);
                    }
                }
                Mode::Programmer => {
                    if let Some(value) = self.program.memory.get(i).copied() { self.program.recall(value); }
                }
                _ => {}
            },
            Command::MemoryRemove(i) => match self.mode {
                Mode::Standard if i < self.standard.memory.len() => { self.standard.memory.remove(i); }
                Mode::Scientific if i < self.scientific_memory.len() => { self.scientific_memory.remove(i); }
                Mode::Programmer if i < self.program.memory.len() => { self.program.memory.remove(i); }
                _ => {}
            },
            Command::ScientificText(value) => {
                let value = bounded_text(&value, 512);
                // Controlled TextBox notifications may repeat a value just published by the model.
                if self.scientific != value {
                    self.scientific = value;
                    self.scientific_dirty = true;
                }
            }
            Command::ToggleScientificSecond => self.scientific_second = !self.scientific_second,
            Command::Angle(index) => {
                self.angle = match index { 0 => Angle::Degrees, 1 => Angle::Radians, 2 => Angle::Gradians, _ => self.angle };
            }
            Command::ToggleNotation => {
                self.notation = !self.notation;
                if let Ok(value) = self.scientific_result.parse::<f64>() {
                    self.scientific_result = if self.notation { format!("{value:.12e}") } else { number(value) };
                }
            }
            Command::Radix(radix) => self.program.radix = radix,
            Command::Word(bits) => self.program.width(bits),
            Command::BitsView(value) => self.bits_view = value,
            Command::Bit(bit) => self.program.toggle(bit),
            Command::GraphAdd => self.graph.add(),
            Command::GraphRemove(i) => self.graph.remove(i),
            Command::GraphEdit(i, text) => self.graph.edit(i, &text),
            Command::GraphZoom(factor) => self.graph.zoom(factor),
            Command::GraphPan(dx, dy) => self.graph.pan(dx, dy),
            Command::GraphReset => self.graph.reset(),
            Command::GraphPointer(enabled) => {
                self.graph_pointer = enabled;
                if !enabled { self.graph.cursor = None; }
            }
            Command::GraphCursor(point) => self.graph.cursor = point.filter(|p| p.x.is_finite() && p.y.is_finite()),
            Command::DateMode(value) => self.date_offset = value,
            Command::Subtract(value) => self.subtract = value,
            Command::DateFrom(value) => self.date_from = bounded_text(&value, 10),
            Command::DateTo(value) => self.date_to = bounded_text(&value, 10),
            Command::Years(value) => self.years = bounded_text(&value, 6),
            Command::Months(value) => self.months = bounded_text(&value, 6),
            Command::Days(value) => self.days = bounded_text(&value, 6),
            Command::UnitFrom(i) if i < self.category.units().len() => self.unit_from = i,
            Command::UnitTo(i) if i < self.category.units().len() => self.unit_to = i,
            Command::ConversionText(value) => self.conversion_input = bounded_text(&value, 64),
            Command::SwapUnits => {
                if let Ok(result) = self.conversion() {
                    self.conversion_input = result.to_string();
                }
                std::mem::swap(&mut self.unit_from, &mut self.unit_to);
            }
            _ => {}
        }
    }

    fn standard_key(&mut self, label: &str) {
        match label {
            "+" => self.standard.operator(Op::Add), "−" => self.standard.operator(Op::Sub),
            "×" => self.standard.operator(Op::Mul), "÷" => self.standard.operator(Op::Div),
            "=" => self.standard.equals(), "C" => self.standard.clear(), "CE" => self.standard.clear_entry(),
            "⌫" => self.standard.backspace(),
            "1/x" | "x²" | "√x" | "+/−" | "%" => self.standard.unary(label),
            _ => if label.len() == 1 { self.standard.input(label.chars().next().unwrap_or(' ')); },
        }
    }

    fn scientific_format(&self, value: f64) -> String {
        if self.notation { format!("{value:.12e}") } else { number(value) }
    }

    // Preview a complete expression, without adding a history
    // record or reporting errors for an expression still being entered.
    pub fn scientific_display(&self) -> (String, bool) {
        if !self.scientific_dirty {
            return (self.scientific_result.clone(), self.scientific_result.parse::<f64>().is_err());
        }
        if self.scientific.trim().is_empty() { return ("0".into(), false); }
        match expression::evaluate(&self.scientific, 0.0, self.angle) {
            Ok(value) => (self.scientific_format(value), false),
            Err(_) => ("—".into(), false),
        }
    }

    fn scientific_memory_value(&self) -> Option<f64> {
        let value = if self.scientific_dirty {
            expression::evaluate(&self.scientific, 0.0, self.angle).ok()
        } else {
            self.scientific_result.parse::<f64>().ok()
        };
        value.filter(|value| value.is_finite())
    }

    fn scientific_recall(&mut self, value: &str) {
        if !self.scientific_dirty { self.scientific.clear(); }
        let start = scientific_operand_start(&self.scientific);
        let mut next = self.scientific[..start].to_owned();
        // Wrap negative/exponential values as a single operand.
        next.push('(');
        next.push_str(value);
        next.push(')');
        if next.len() <= 512 { self.scientific = next; self.scientific_dirty = true; }
    }

    // A click after equals either starts fresh (digits/constants), chains the
    // committed result (operators/functions), or edits the previous expression.
    fn scientific_key(&mut self, label: &str) {
        match label {
            "=" => {
                if self.scientific.trim().is_empty() { return; }
                match expression::evaluate(&self.scientific, 0.0, self.angle) {
                    Ok(value) => {
                        self.scientific_result = self.scientific_format(value);
                        if self.scientific_history.len() == 100 { self.scientific_history.remove(0); }
                        self.scientific_history.push((self.scientific.clone(), self.scientific_result.clone()));
                    }
                    Err(error) => self.scientific_result = error.into(),
                }
                self.scientific_dirty = false;
                return;
            }
            "C" => {
                self.scientific.clear();
                self.scientific_result = "0".into();
                self.scientific_dirty = false;
                return;
            }
            "CE" => {
                let start = scientific_operand_start(&self.scientific);
                self.scientific.truncate(start);
                self.scientific_dirty = true;
                return;
            }
            "⌫" => {
                self.scientific.pop();
                self.scientific_dirty = true;
                return;
            }
            _ => {}
        }
        let before = self.scientific.clone();
        let was_dirty = self.scientific_dirty;
        let fresh = matches!(label, "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "." | "π" | "e" | "(");
        if !self.scientific_dirty && !self.scientific.is_empty() {
            if fresh {
                self.scientific.clear();
            } else if let Ok(value) = self.scientific_result.parse::<f64>() {
                self.scientific = value.to_string();
            } else {
                // Leave an error expression editable; don't chain an error message.
                self.scientific.clear();
            }
        }
        let start = scientific_operand_start(&self.scientific);
        let operand = self.scientific[start..].trim();
        let replacement = match label {
            "x²" => scientific_wrap(operand, "(", ")^2", false),
            "x³" => scientific_wrap(operand, "(", ")^3", false),
            "√x" => scientific_wrap(operand, "sqrt(", ")", true),
            "∛x" | "cbrt" => scientific_wrap(operand, "cbrt(", ")", true),
            "1/x" => scientific_wrap(operand, "recip(", ")", true),
            "|x|" | "abs" => scientific_wrap(operand, "abs(", ")", true),
            "n!" => scientific_wrap(operand, "(", ")!", false),
            "10ˣ" => scientific_wrap(operand, "10^(", ")", true),
            "2ˣ" => scientific_wrap(operand, "2^(", ")", true),
            "eˣ" => scientific_wrap(operand, "exp(", ")", true),
            "log" => scientific_wrap(operand, "log(", ")", true),
            "log₂" | "log2" => scientific_wrap(operand, "log2(", ")", true),
            "ln" => scientific_wrap(operand, "ln(", ")", true),
            "sin" | "cos" | "tan" | "asin" | "acos" | "atan" |
            "sinh" | "cosh" | "tanh" | "asinh" | "acosh" | "atanh" |
            "floor" | "ceil" | "round" | "trunc" | "exp" => {
                scientific_wrap(operand, &format!("{label}("), ")", true)
            }
            "+/−" => {
                if operand.is_empty() { Some("-".into()) }
                else if let Some(inner) = operand.strip_prefix("-(").and_then(|v| v.strip_suffix(')')) {
                    Some(format!("({inner})"))
                } else if let Some(rest) = operand.strip_prefix('-') {
                    Some(rest.to_owned())
                } else { Some(format!("-({operand})")) }
            }
            _ => None,
        };
        let unary = matches!(label, "x²" | "x³" | "√x" | "∛x" | "cbrt" | "1/x" | "|x|" | "abs" |
            "n!" | "10ˣ" | "2ˣ" | "eˣ" | "log" | "log₂" | "log2" | "ln" |
            "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "sinh" | "cosh" | "tanh" |
            "asinh" | "acosh" | "atanh" | "floor" | "ceil" | "round" | "trunc" | "exp" | "+/−");
        if unary {
            if let Some(replacement) = replacement {
                if start + replacement.len() <= 512 {
                    self.scientific.truncate(start);
                    self.scientific.push_str(&replacement);
                }
            }
        } else {
            let token = match label {
                "π" => "pi", "mod" => "%", "×" => "*", "÷" => "/", "−" => "-",
                "xʸ" => "^",
                // EXP means input a base-10 scientific exponent, not e raised to x.
                "EXP" if operand.parse::<f64>().is_ok() && !operand.contains('e') && !operand.contains('E') => "E",
                "EXP" => "",
                "+" | "-" | "*" | "/" | "^" | "%" | "(" | ")" | "." | "e" |
                "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => label,
                _ => "",
            };
            append(&mut self.scientific, token, 512);
        }
        if self.scientific != before {
            self.scientific_dirty = true;
        } else {
            self.scientific_dirty = was_dirty;
        }
    }

    fn programmer_key(&mut self, key: &str) {
        let op = match key {
            "+" => Some(IntOp::Add), "−" => Some(IntOp::Sub), "×" => Some(IntOp::Mul), "÷" => Some(IntOp::Div),
            "mod" => Some(IntOp::Mod), "AND" => Some(IntOp::And), "OR" => Some(IntOp::Or),
            "XOR" => Some(IntOp::Xor), "NAND" => Some(IntOp::Nand), "NOR" => Some(IntOp::Nor),
            "XNOR" => Some(IntOp::Xnor), "<<" => Some(IntOp::Left), ">>" => Some(IntOp::Right),
            ">>>" => Some(IntOp::LogicalRight), _ => None,
        };
        if let Some(op) = op { self.program.operator(op); return; }
        match key {
            "=" => self.program.equals(), "Clear" | "CE" => self.program.clear(),
            "⌫" => self.program.backspace(), "NOT" => self.program.not(),
            "+/−" => self.program.negate(),
            _ => if key.len() == 1 { self.program.input(key.chars().next().unwrap_or(' ')); },
        }
    }

    fn memory_action(&mut self, key: &str) {
        match self.mode {
            Mode::Standard => self.standard.memory_action(key),
            Mode::Programmer => self.program.memory_action(key),
            Mode::Scientific => match key {
                "MC" => self.scientific_memory.clear(),
                "MR" => if let Some(value) = self.scientific_memory.last().cloned() {
                    self.scientific_recall(&value);
                },
                "MS" => if let Some(value) = self.scientific_memory_value() {
                    if self.scientific_memory.len() == 100 { self.scientific_memory.remove(0); }
                    self.scientific_memory.push(number(value));
                },
                "M+" | "M−" => if let Some(value) = self.scientific_memory_value() {
                    let delta = if key == "M+" { value } else { -value };
                    let old = self.scientific_memory.last().and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
                    if (old + delta).is_finite() {
                        if let Some(last) = self.scientific_memory.last_mut() { *last = number(old + delta); }
                        else { self.scientific_memory.push(number(delta)); }
                    }
                },
                _ => {}
            },
            _ => {}
        }
    }

    fn conversion_key(&mut self, key: &str) {
        match key {
            "Clear" => self.conversion_input.clear(),
            "⌫" => { self.conversion_input.pop(); }
            "+/−" => {
                if self.conversion_input.starts_with('-') { self.conversion_input.remove(0); }
                else if self.conversion_input.len() < 64 { self.conversion_input.insert(0, '-'); }
            }
            "." if self.conversion_input.contains('.') => {}
            _ => if key == "." || (key.len() == 1 && key.as_bytes()[0].is_ascii_digit()) {
                append(&mut self.conversion_input, key, 64);
            },
        }
    }

    pub fn conversion(&self) -> Result<f64, &'static str> {
        self.conversion_input.parse::<f64>().map_err(|_| "Enter a valid number")
            .and_then(|v| conversion::convert(self.category, self.unit_from, self.unit_to, v))
    }

    pub fn date_result(&self) -> Result<String, &'static str> {
        let from = date::parse(&self.date_from)?;
        if !self.date_offset {
            let to = date::parse(&self.date_to)?;
            let days = date::difference(from, to);
            let absolute = days.unsigned_abs();
            let direction = if days < 0 { " (before start)" } else { "" };
            Ok(format!("{absolute} days{direction}\n{} weeks and {} days", absolute / 7, absolute % 7))
        } else {
            let parse = |value: &str| value.parse::<u32>().map_err(|_| "Enter a non-negative whole number");
            let result = date::offset(from, parse(&self.years)?, parse(&self.months)?, parse(&self.days)?, self.subtract)?;
            Ok(result.to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_mode_switch_preserves_engine_state() {
        let mut m = Model::default();
        for key in ["3", "+", "5", "="] { m.dispatch(Command::Key(key.into())); }
        assert_eq!(m.standard.display, "8");
        m.dispatch(Command::SelectMode(1));
        m.dispatch(Command::ScientificText("2+3*4".into()));
        m.dispatch(Command::Key("=".into()));
        assert_eq!(m.scientific_result, "14");
        m.dispatch(Command::SelectMode(0));
        assert_eq!(m.standard.display, "8");
        m.dispatch(Command::SelectMode(99));
        assert_eq!(m.mode, Mode::Standard);
    }

    fn science_keys(m: &mut Model, keys: &[&str]) {
        for key in keys { m.dispatch(Command::Key((*key).into())); }
    }

    #[test]
    fn scientific_preview_and_result_chaining() {
        let mut m = Model::default();
        m.dispatch(Command::SelectMode(1));
        science_keys(&mut m, &["2", "+", "9", "√x"]);
        assert_eq!(m.scientific_display(), ("5".into(), false));
        assert!(m.scientific_history.is_empty());
        science_keys(&mut m, &["=", "×", "4", "="]);
        assert_eq!(m.scientific_result, "20");
        science_keys(&mut m, &["7"]);
        assert_eq!(m.scientific, "7");
        assert_eq!(m.scientific_display(), ("7".into(), false));
    }

    #[test]
    fn scientific_alternate_functions_and_exponent_entry() {
        let mut m = Model::default();
        m.dispatch(Command::SelectMode(1));
        m.dispatch(Command::ToggleScientificSecond);
        assert!(m.scientific_second);
        for (keys, expected) in [
            (&["2", "x³"][..], 8.0),
            (&["8", "∛x"][..], 2.0),
            (&["3", "2ˣ"][..], 8.0),
            (&["8", "log₂"][..], 3.0),
            (&["1", "eˣ"][..], std::f64::consts::E),
            (&["1", ".", "2", "EXP", "−", "3"][..], 0.0012),
            (&["7", "+/−"][..], -7.0),
            (&["7", "+/−", "+/−"][..], 7.0),
        ] {
            science_keys(&mut m, &["C"]);
            science_keys(&mut m, keys);
            science_keys(&mut m, &["="]);
            let actual = m.scientific_result.parse::<f64>().expect(&m.scientific_result);
            assert!((actual - expected).abs() < 1e-9, "{}", m.scientific);
        }
        m.dispatch(Command::ToggleScientificSecond);
        assert!(!m.scientific_second);
    }

    #[test]
    fn scientific_memory_preview_and_incomplete_expression() {
        let mut m = Model::default();
        m.dispatch(Command::SelectMode(1));
        science_keys(&mut m, &["2", "+", "3"]);
        m.dispatch(Command::Memory("MS".into()));
        assert_eq!(m.scientific_memory, vec!["5".to_owned()]);
        science_keys(&mut m, &["+"]);
        assert_eq!(m.scientific_display(), ("—".into(), false));
        m.dispatch(Command::Memory("MS".into()));
        assert_eq!(m.scientific_memory.len(), 1);
        m.dispatch(Command::Memory("MR".into()));
        assert_eq!(m.scientific_display(), ("10".into(), false));
        science_keys(&mut m, &["C", "3", "0", "sin", "="]);
        assert_eq!(m.scientific_result, "0.5");
    }

    #[test]
    fn model_programmer_hex_clear_distinct() {
        let mut m = Model::default();
        m.dispatch(Command::SelectMode(3));
        m.dispatch(Command::Radix(Radix::Hex));
        m.dispatch(Command::Key("C".into()));
        assert_eq!(m.program.value, 12);
        m.dispatch(Command::Key("Clear".into()));
        assert_eq!(m.program.value, 0);
        m.dispatch(Command::Word(8));
        m.dispatch(Command::Bit(7));
        m.dispatch(Command::Bit(63));
        assert_eq!(m.program.value, 128);
    }

    #[test]
    fn model_invalid_input_and_unit_indices() {
        let mut m = Model::default();
        m.dispatch(Command::SelectMode(7));
        m.dispatch(Command::UnitFrom(usize::MAX));
        assert!(m.unit_from < m.category.units().len());
        m.dispatch(Command::ConversionText("NaN".into()));
        assert!(m.conversion().is_err());
        m.dispatch(Command::ScientificText("🦀".repeat(200)));
        assert!(m.scientific.len() <= 512);
        m.dispatch(Command::MemoryRemove(usize::MAX));
    }
}
