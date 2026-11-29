use super::*;
use crate::Error;

fn at(y: u16, mo: u8, d: u8, h: u8, mi: u8, s: u8) -> UtcDateTime {
    UtcDateTime::new(y, mo, d, h, mi, s).unwrap()
}

#[test]
fn test_the_formats_of_a_datetime() {
    let moment = at(2026, 11, 27, 14, 30, 5);
    assert_eq!(moment.compact(), "20261127T143005");
    assert_eq!(moment.digits(), "20261127143005");
    assert_eq!(moment.iso(), "2026-11-27T14:30:05Z");
    assert_eq!(moment.date(), "2026-11-27");
    assert_eq!(
        (
            moment.year_string(),
            moment.month_string(),
            moment.day_string()
        ),
        ("2026".into(), "11".into(), "27".into())
    );
}

#[test]
fn test_every_field_is_zero_padded() {
    let moment = at(7, 1, 2, 3, 4, 5);
    assert_eq!(moment.compact(), "00070102T030405");
    assert_eq!(moment.iso(), "0007-01-02T03:04:05Z");
    assert_eq!(moment.year_string(), "0007");
    assert_eq!(moment.month_string(), "01");
    assert_eq!(moment.day_string(), "02");
}

#[test]
fn test_the_limits_of_each_field_are_accepted() {
    assert!(UtcDateTime::new(9999, 12, 31, 23, 59, 59).is_ok());
    assert!(UtcDateTime::new(0, 1, 1, 0, 0, 0).is_ok());
}

#[test]
fn test_a_field_out_of_range_is_refused_naming_it() {
    let refused = |result: Result<UtcDateTime, Error>, field: &str| match result {
        Err(Error::InvalidDateTime { field: named, .. }) => assert_eq!(named, field),
        other => panic!("{field}: {other:?}"),
    };
    refused(UtcDateTime::new(10000, 1, 1, 0, 0, 0), "year");
    refused(UtcDateTime::new(2026, 0, 1, 0, 0, 0), "month");
    refused(UtcDateTime::new(2026, 13, 1, 0, 0, 0), "month");
    refused(UtcDateTime::new(2026, 1, 0, 0, 0, 0), "day");
    refused(UtcDateTime::new(2026, 1, 32, 0, 0, 0), "day");
    refused(UtcDateTime::new(2026, 1, 1, 24, 0, 0), "hour");
    refused(UtcDateTime::new(2026, 1, 1, 0, 60, 0), "minute");
    refused(UtcDateTime::new(2026, 1, 1, 0, 0, 60), "second");
}

#[test]
fn test_the_days_of_each_month_are_the_calendars() {
    for (month, days) in [
        (1, 31),
        (3, 31),
        (4, 30),
        (5, 31),
        (6, 30),
        (7, 31),
        (8, 31),
        (9, 30),
        (10, 31),
        (11, 30),
        (12, 31),
    ] {
        assert!(
            UtcDateTime::new(2026, month, days, 0, 0, 0).is_ok(),
            "{month}/{days}"
        );
        assert!(
            UtcDateTime::new(2026, month, days + 1, 0, 0, 0).is_err(),
            "{month}/{}",
            days + 1
        );
    }
}

#[test]
fn test_february_has_a_leap_day_in_leap_years_only() {
    assert!(UtcDateTime::new(2024, 2, 29, 0, 0, 0).is_ok());
    assert!(UtcDateTime::new(2026, 2, 29, 0, 0, 0).is_err());
    assert!(UtcDateTime::new(2026, 2, 28, 0, 0, 0).is_ok());
    assert!(
        UtcDateTime::new(1900, 2, 29, 0, 0, 0).is_err(),
        "not a leap year: divisible by 100"
    );
    assert!(
        UtcDateTime::new(2000, 2, 29, 0, 0, 0).is_ok(),
        "a leap year: divisible by 400"
    );
    assert!(UtcDateTime::new(2024, 2, 30, 0, 0, 0).is_err());
}
