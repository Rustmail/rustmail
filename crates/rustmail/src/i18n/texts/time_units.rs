use std::time::Duration;

const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;

#[derive(Debug, Clone, Copy)]
pub enum TimeUnit {
    Day,
    Hour,
    Minute,
    Second,
}

pub fn two_largest_units(duration: Duration) -> Vec<(u64, TimeUnit)> {
    let seconds = duration.as_secs();
    if seconds == 0 {
        return vec![(0, TimeUnit::Second)];
    }

    [
        (seconds / DAY, TimeUnit::Day),
        (seconds % DAY / HOUR, TimeUnit::Hour),
        (seconds % HOUR / MINUTE, TimeUnit::Minute),
        (seconds % MINUTE, TimeUnit::Second),
    ]
    .into_iter()
    .skip_while(|(amount, _)| *amount == 0)
    .take(2)
    .filter(|(amount, _)| *amount > 0)
    .collect()
}
