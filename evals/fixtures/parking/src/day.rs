use crate::charge::{charge, DAY_CAP};

pub const DAY: u32 = 1_440;

/// What a stay of more than a day costs: each whole day at the cap, and the rest as a stay of its
/// own, with its own grace period.
pub fn long_stay(minutes: u32) -> i64 {
    let days = (minutes / DAY) as i64;
    days * DAY_CAP + charge(minutes % DAY)
}
