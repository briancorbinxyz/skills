//! When a loading bay is free.

pub type Span = (u32, u32);

/// The free spans of a day, in order, given when it opens and closes and when it's booked.
///
/// Bookings can come in any order, overlap, and run outside opening hours. Each needs `clean` minutes
/// after it before the bay is free, but none before it. A free span shorter than `least` is left
/// out. A booking that ends when it starts, or before, isn't one.
pub fn free(open: Span, booked: &[Span], clean: u32, least: u32) -> Vec<Span> {
    let mut booked: Vec<Span> = booked.iter().copied().filter(|(from, to)| from < to).collect();
    booked.sort();
    let mut spans = Vec::new();
    let mut at = open.0;
    for (from, to) in booked {
        let until = from.min(open.1);
        if until > at && until - at >= least {
            spans.push((at, until));
        }
        at = at.max(to + clean);
    }
    if open.1 > at && open.1 - at >= least {
        spans.push((at, open.1));
    }
    spans
}
