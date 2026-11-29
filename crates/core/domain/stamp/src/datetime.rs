//! A UTC date and time, given to the stamp (nothing here reads a clock).

use crate::Error;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UtcDateTime {
    year: u16,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8,
}

fn is_leap(year: u16) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

fn days_in(year: u16, month: u8) -> u8 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn check(field: &str, value: u64, valid: bool) -> Result<(), Error> {
    if valid {
        Ok(())
    } else {
        Err(Error::InvalidDateTime {
            field: field.to_string(),
            value,
        })
    }
}

impl UtcDateTime {
    /// A moment of the calendar: year 0 to 9999.
    pub fn new(
        year: u16,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
    ) -> Result<UtcDateTime, Error> {
        check("year", year.into(), year <= 9999)?;
        check("month", month.into(), (1..=12).contains(&month))?;
        check("day", day.into(), day >= 1 && day <= days_in(year, month))?;
        check("hour", hour.into(), hour < 24)?;
        check("minute", minute.into(), minute < 60)?;
        check("second", second.into(), second < 60)?;
        Ok(UtcDateTime {
            year,
            month,
            day,
            hour,
            minute,
            second,
        })
    }

    /// The moment `seconds` after (or, negative, before) 1970-01-01T00:00:00Z,
    /// in the proleptic Gregorian calendar; years 0 to 9999.
    pub fn from_unix_seconds(seconds: i64) -> Result<UtcDateTime, Error> {
        let days = seconds.div_euclid(86_400);
        let rest = seconds.rem_euclid(86_400);
        // Howard Hinnant's civil-from-days, on days counted from 0000-03-01.
        let shifted = days + 719_468;
        let era = shifted.div_euclid(146_097);
        let day_of_era = shifted.rem_euclid(146_097);
        let year_of_era =
            (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_index = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * month_index + 2) / 5 + 1;
        let month = if month_index < 10 {
            month_index + 3
        } else {
            month_index - 9
        };
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        let year = u16::try_from(year).map_err(|_| Error::InvalidDateTime {
            field: "year".to_string(),
            value: year.unsigned_abs(),
        })?;
        // The calendar's own numbers: month 1-12, day 1-31, time of day.
        let narrow = |n: i64| u8::try_from(n).unwrap_or(u8::MAX);
        UtcDateTime::new(
            year,
            narrow(month),
            narrow(day),
            narrow(rest / 3_600),
            narrow(rest % 3_600 / 60),
            narrow(rest % 60),
        )
    }

    /// `20261127T143000Z`: the instant in ISO 8601 basic form, which a stamp's
    /// identifier can hold (a `:` cannot be in one).
    pub fn compact(&self) -> String {
        format!(
            "{}T{:02}{:02}{:02}Z",
            self.compact_date(),
            self.hour,
            self.minute,
            self.second
        )
    }

    /// `2026-11-27T14:30:00Z`: RFC 3339, the form template variables use.
    pub fn iso(&self) -> String {
        format!(
            "{}T{:02}:{:02}:{:02}Z",
            self.date(),
            self.hour,
            self.minute,
            self.second
        )
    }

    /// `2026-11-27`.
    pub fn date(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    fn compact_date(&self) -> String {
        format!("{:04}{:02}{:02}", self.year, self.month, self.day)
    }

    pub fn year_string(&self) -> String {
        format!("{:04}", self.year)
    }

    pub fn month_string(&self) -> String {
        format!("{:02}", self.month)
    }

    pub fn day_string(&self) -> String {
        format!("{:02}", self.day)
    }
}

#[cfg(test)]
#[path = "datetime.test.rs"]
mod tests;
