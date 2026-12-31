#![forbid(unsafe_code)]

pub mod conversion;
pub mod date;
pub mod expression;
pub mod graph;
pub mod model;
pub mod programmer;
pub mod standard;
pub mod ui_layout;

pub fn finite(value: f64) -> Result<f64, &'static str> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err("Result is undefined or out of range")
    }
}

pub fn number(value: f64) -> String {
    if value == 0.0 {
        return "0".into();
    }
    if value.abs() >= 1e16 || value.abs() < 1e-9 {
        return format!("{value:.12e}");
    }
    format!("{value:.12}").trim_end_matches('0').trim_end_matches('.').to_owned()
}
