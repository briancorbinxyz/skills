/// The first ten minutes are free.
pub const GRACE: u32 = 10;
pub const HOURLY: i64 = 250;
/// The most a day costs.
pub const DAY_CAP: i64 = 1_800;

/// What a stay costs: nothing within the grace period, then each hour or part of one, up to the
/// day's cap. The grace period isn't taken off a longer stay.
pub fn charge(minutes: u32) -> i64 {
    if minutes <= GRACE {
        return 0;
    }
    let hours = minutes.div_ceil(60) as i64;
    (hours * HOURLY).min(DAY_CAP)
}
