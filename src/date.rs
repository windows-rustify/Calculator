use chrono::{Days, Months, NaiveDate};

pub fn parse(input: &str) -> Result<NaiveDate, &'static str> {
    if input.len() != 10 { return Err("Enter a date in YYYY-MM-DD format"); }
    NaiveDate::parse_from_str(input, "%Y-%m-%d").map_err(|_| "Invalid date; use YYYY-MM-DD")
}
pub fn difference(a: NaiveDate, b: NaiveDate) -> i64 { b.signed_duration_since(a).num_days() }
pub fn offset(date: NaiveDate, years: u32, months: u32, days: u32, subtract: bool) -> Result<NaiveDate, &'static str> {
    let months = years.checked_mul(12).and_then(|v| v.checked_add(months)).ok_or("Date out of range")?;
    let shifted = if subtract { date.checked_sub_months(Months::new(months)) } else { date.checked_add_months(Months::new(months)) }.ok_or("Date out of range")?;
    if subtract { shifted.checked_sub_days(Days::new(u64::from(days))) } else { shifted.checked_add_days(Days::new(u64::from(days))) }.ok_or("Date out of range")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn date_leap_and_month_end() {
        let a = parse("2024-01-31").unwrap();
        assert_eq!(offset(a,0,1,0,false).unwrap().to_string(), "2024-02-29");
        assert_eq!(difference(a,parse("2024-03-01").unwrap()),30);
        assert!(parse("2023-02-29").is_err());
        assert!(offset(a,u32::MAX,1,0,false).is_err());
    }
}
