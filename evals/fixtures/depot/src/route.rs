//! A driver's day: when they reach each stop, and when they have to rest.

pub const DRIVE: u32 = 270;
pub const REST: u32 = 45;

#[derive(Debug, Clone)]
pub struct Stop {
    /// Minutes of driving from the stop before.
    pub drive: u32,
    pub opens: u32,
    pub closes: u32,
    /// Minutes spent there.
    pub work: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Visit {
    pub arrives: u32,
    pub starts: u32,
    pub leaves: u32,
    pub late: bool,
}

/// The visits of a day that sets off at `start`.
///
/// A driver never drives more than DRIVE minutes without a rest of REST minutes. If the next leg
/// would take them past that, they rest before setting off on it. A wait of REST minutes or more for
/// a stop to open counts as a rest, and a shorter one doesn't, nor does the work. No leg is longer
/// than DRIVE.
///
/// Work starts on arrival, or when the stop opens if that's later. A visit is late if it starts
/// after the stop closes, and it's made all the same.
pub fn plan(start: u32, stops: &[Stop]) -> Vec<Visit> {
    let (mut now, mut driven) = (start, 0);
    let mut visits = Vec::new();
    for stop in stops {
        if driven + stop.drive > DRIVE {
            now += REST;
            driven = 0;
        }
        driven += stop.drive;
        let arrives = now + stop.drive;
        let starts = arrives.max(stop.opens);
        if starts - arrives >= REST {
            driven = 0;
        }
        now = starts + stop.work;
        visits.push(Visit { arrives, starts, leaves: now, late: starts > stop.closes });
    }
    visits
}

/// The latest a day can set off with no visit late, looking back from `latest`, or None if there's
/// no such time.
pub fn latest_start(latest: u32, stops: &[Stop]) -> Option<u32> {
    (0..=latest).rev().find(|&start| plan(start, stops).iter().all(|visit| !visit.late))
}
