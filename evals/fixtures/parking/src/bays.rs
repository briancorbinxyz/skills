/// A stay in a bay: from `start`, up to but not including `end`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stay {
    pub start: u32,
    pub end: u32,
}

/// Whether two stays need the bay at once. One may start the minute the other ends.
pub fn overlap(a: Stay, b: Stay) -> bool {
    a.start < b.end && b.start < a.end
}

/// The most cars in at once, which is how many bays the stays need.
pub fn bays_needed(stays: &[Stay]) -> usize {
    let mut changes: Vec<(u32, i32)> = Vec::new();
    for stay in stays.iter().filter(|stay| stay.start < stay.end) {
        changes.push((stay.start, 1));
        changes.push((stay.end, -1));
    }
    // At the same minute a car leaves before another takes its bay: -1 sorts before 1.
    changes.sort();
    let (mut now, mut most) = (0, 0);
    for (_, change) in changes {
        now += change;
        most = most.max(now);
    }
    most as usize
}
