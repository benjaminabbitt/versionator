use super::*;
use crate::Error;

fn at(y: u16, mo: u8, d: u8, h: u8, mi: u8, s: u8) -> UtcDateTime {
    UtcDateTime::new(y, mo, d, h, mi, s).unwrap()
}

#[test]
fn test_the_formats_of_a_datetime() {
    let moment = at(2026, 11, 27, 14, 30, 5);
    assert_eq!(moment.compact(), "20261127T143005Z");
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
    assert_eq!(moment.compact(), "00070102T030405Z");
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

#[test]
fn test_unix_seconds_are_read_as_utc() {
    for (seconds, expected) in [
        (0, "1970-01-01T00:00:00Z"),
        (-1, "1969-12-31T23:59:59Z"),
        (86_399, "1970-01-01T23:59:59Z"),
        (86_400, "1970-01-02T00:00:00Z"),
        (951_782_400, "2000-02-29T00:00:00Z"),
        (1_700_000_000, "2023-11-14T22:13:20Z"),
        (1_709_208_000, "2024-02-29T12:00:00Z"),
        (4_102_444_800, "2100-01-01T00:00:00Z"),
        (253_402_300_799, "9999-12-31T23:59:59Z"),
    ] {
        assert_eq!(
            UtcDateTime::from_unix_seconds(seconds).unwrap().iso(),
            expected,
            "{seconds}"
        );
    }
}

#[test]
fn test_unix_seconds_outside_years_0_to_9999_are_refused() {
    assert!(matches!(
        UtcDateTime::from_unix_seconds(253_402_300_800),
        Err(Error::InvalidDateTime { ref field, .. }) if field == "year"
    ));
    assert!(
        UtcDateTime::from_unix_seconds(-62_167_219_200).is_ok(),
        "year 0, 1 January"
    );
    assert!(UtcDateTime::from_unix_seconds(-62_167_219_201).is_err());
}

#[test]
fn test_unix_seconds_are_dates_across_the_calendar() {
    for (seconds, iso) in [
        (0, "1970-01-01T00:00:00Z"),
        (-1, "1969-12-31T23:59:59Z"),
        (951_782_400, "2000-02-29T00:00:00Z"),
        (1_078_012_800, "2004-02-29T00:00:00Z"),
        (1_582_934_400, "2020-02-29T00:00:00Z"),
        (1_700_000_000, "2023-11-14T22:13:20Z"),
        (4_102_444_800, "2100-01-01T00:00:00Z"),
        (4_107_542_400, "2100-03-01T00:00:00Z"),
        (-2_208_988_800, "1900-01-01T00:00:00Z"),
        (-11_670_998_400, "1600-02-29T00:00:00Z"),
        (253_402_300_799, "9999-12-31T23:59:59Z"),
    ] {
        assert_eq!(
            UtcDateTime::from_unix_seconds(seconds).unwrap().iso(),
            iso,
            "{seconds}"
        );
    }
}
