//! When an order arrives. Days are numbered, and day 0 is a Monday.

pub const CUT_OFF: u32 = 17 * 60;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Service {
    Standard,
    Express,
}

/// Whether anything is delivered on a day: Monday to Friday, and for Express on Saturday too. Never
/// on a holiday.
pub fn works(day: u32, service: Service, holidays: &[u32]) -> bool {
    let last = if service == Service::Express { 5 } else { 4 };
    day % 7 <= last && !holidays.contains(&day)
}

/// The day an order arrives, `days` working days after the one it's taken on.
///
/// An order is taken on the day it's placed if that's a working day and it's before CUT_OFF, and
/// otherwise on the next working day. With `days` at 0 it arrives the day it's taken.
pub fn arrives(day: u32, minute: u32, days: u32, service: Service, holidays: &[u32]) -> u32 {
    let mut at = day;
    if minute >= CUT_OFF {
        at += 1;
    }
    while !works(at, service, holidays) {
        at += 1;
    }
    for _ in 0..days {
        at += 1;
        while !works(at, service, holidays) {
            at += 1;
        }
    }
    at
}

/// How many working days late an order came: the working days after the one it was due, up to and
/// including the one it came. An early order is 0 days late.
pub fn late(due: u32, came: u32, service: Service, holidays: &[u32]) -> usize {
    (due + 1..=came).filter(|&day| works(day, service, holidays)).count()
}
