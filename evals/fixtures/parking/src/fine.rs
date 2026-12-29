pub const FINE: i64 = 6_000;
/// Paid within this many days, a fine is halved.
pub const EARLY_DAYS: u32 = 14;
/// From this day on, it goes up by half.
pub const LATE_DAYS: u32 = 28;

/// What a fine costs on the day it's paid, counted from the day it was given (day 0).
pub fn fine_due(day: u32) -> i64 {
    if day <= EARLY_DAYS {
        FINE / 2
    } else if day < LATE_DAYS {
        FINE
    } else {
        FINE + FINE / 2
    }
}
