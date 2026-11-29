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

    /// `20261127T143000`: the stamp's datetime.
    pub fn compact(&self) -> String {
        format!(
            "{}T{:02}{:02}{:02}",
            self.compact_date(),
            self.hour,
            self.minute,
            self.second
        )
    }

    /// `20261127143000`.
    pub fn digits(&self) -> String {
        format!(
            "{}{:02}{:02}{:02}",
            self.compact_date(),
            self.hour,
            self.minute,
            self.second
        )
    }

    /// `2026-11-27T14:30:00Z`.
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
