//! The two ports the composition root implements itself: the system clock and
//! the process's variables, which it read once.

use std::time::{SystemTime, UNIX_EPOCH};

use process_env::EnvSnapshot;
use versionator_ports::{Clock, Environment};
use versionator_stamp::UtcDateTime;

/// The time the build is made at: now, in UTC.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> UtcDateTime {
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        UtcDateTime::from_unix_seconds(i64::try_from(seconds).unwrap_or_default())
            .unwrap_or_else(|_| UtcDateTime::from_unix_seconds(0).expect("the epoch is a date"))
    }
}

/// The variables of a snapshot of the process's environment.
pub struct SnapshotEnvironment<'a>(pub &'a EnvSnapshot);

impl Environment for SnapshotEnvironment<'_> {
    fn var(&self, name: &str) -> Option<String> {
        self.0.utf8(name).map(str::to_string)
    }
}

#[cfg(test)]
#[path = "ports.test.rs"]
mod tests;
