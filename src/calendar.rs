//! Civil dates as whole day numbers (days since 1970-01-01, proleptic Gregorian).

use std::fmt;
use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Error, bail};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Date(i32);

impl Date {
    pub fn from_ymd(year: i32, month: u32, day: u32) -> Option<Self> {
        let date = Self(days_from_civil(year, month, day));
        (date.ymd() == (year, month, day)).then_some(date)
    }

    pub fn new_year(year: i32) -> Self {
        Self(days_from_civil(year, 1, 1))
    }

    /// Today in UTC.
    pub fn today() -> Self {
        let seconds = SystemTime::now().duration_since(UNIX_EPOCH).expect("the clock is past 1970").as_secs();
        Self((seconds / 86_400) as i32)
    }

    pub fn ymd(self) -> (i32, u32, u32) {
        civil_from_days(self.0)
    }

    pub fn year(self) -> i32 {
        self.ymd().0
    }

    /// Whole days from `earlier` to `self`; negative if `self` comes first.
    pub fn days_since(self, earlier: Self) -> i32 {
        self.0 - earlier.0
    }

    pub fn plus_days(self, days: i32) -> Self {
        Self(self.0 + days)
    }
}

impl FromStr for Date {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let digits = |range: std::ops::Range<usize>| -> Option<u32> {
            let part = text.get(range)?;
            part.bytes().all(|b| b.is_ascii_digit()).then(|| part.parse().ok())?
        };
        let separators = text.len() == 10 && text.as_bytes()[4] == b'-' && text.as_bytes()[7] == b'-';
        let parsed = match (separators, digits(0..4), digits(5..7), digits(8..10)) {
            (true, Some(y), Some(m), Some(d)) => Self::from_ymd(y as i32, m, d),
            _ => None,
        };
        match parsed {
            Some(date) => Ok(date),
            None => bail!("invalid ISO date: {text}"),
        }
    }
}

impl TryFrom<String> for Date {
    type Error = Error;

    fn try_from(text: String) -> Result<Self, Error> {
        text.parse()
    }
}

impl From<Date> for String {
    fn from(date: Date) -> Self {
        date.to_string()
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (y, m, d) = self.ymd();
        write!(f, "{y:04}-{m:02}-{d:02}")
    }
}

// Howard Hinnant's civil calendar algorithms: https://howardhinnant.github.io/date_algorithms.html
fn days_from_civil(year: i32, month: u32, day: u32) -> i32 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * ((month as i32 + 9) % 12) + 2) / 5 + day as i32 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(days: i32) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i32::from(month <= 2), month, day)
}

#[cfg(test)]
mod tests {
    use expect_test::expect;

    use super::*;

    #[test]
    fn every_day_has_one_name() {
        // One whole cycle of 400 years.
        let first = Date::new_year(1900);
        for days in 0..146_097 {
            let date = first.plus_days(days);
            let (year, month, day) = date.ymd();
            assert_eq!(Date::from_ymd(year, month, day), Some(date));
            assert_eq!(date.to_string().parse::<Date>().unwrap(), date);
            assert_eq!(date.days_since(first), days);
        }
    }

    #[test]
    fn parsing() {
        let epoch = Date::new_year(1970);
        let texts = ["1970-01-01", "2000-02-29", "2024-02-29", "2026-12-23", "1900-02-29", "2026-02-29", "2026-04-31", "2026-13-01", "2026-00-10"];
        let odd = ["2026-1-01", "26-01-01", "2026-01-01T00:00", "2026/01/01", "+026-01-01", "", "二〇二六"];
        let read = |text: &&str| match text.parse::<Date>() {
            Ok(date) => format!("{date} is day {}\n", date.days_since(epoch)),
            Err(error) => format!("{error}\n"),
        };
        expect![[r#"
            1970-01-01 is day 0
            2000-02-29 is day 11016
            2024-02-29 is day 19782
            2026-12-23 is day 20810
            invalid ISO date: 1900-02-29
            invalid ISO date: 2026-02-29
            invalid ISO date: 2026-04-31
            invalid ISO date: 2026-13-01
            invalid ISO date: 2026-00-10
            invalid ISO date: 2026-1-01
            invalid ISO date: 26-01-01
            invalid ISO date: 2026-01-01T00:00
            invalid ISO date: 2026/01/01
            invalid ISO date: +026-01-01
            invalid ISO date: 
            invalid ISO date: 二〇二六
        "#]]
        .assert_eq(&texts.iter().chain(&odd).map(read).collect::<String>());
    }
}
