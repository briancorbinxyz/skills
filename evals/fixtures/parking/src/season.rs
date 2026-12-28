pub const MONTHLY: i64 = 9_000;

/// A season ticket's price: monthly, with a month free in each full year, then 10% off the whole
/// price from six months.
pub fn season_ticket(months: u32) -> i64 {
    let free = months / 12;
    let price = (months - free) as i64 * MONTHLY;
    if months >= 6 {
        price - price / 10
    } else {
        price
    }
}
