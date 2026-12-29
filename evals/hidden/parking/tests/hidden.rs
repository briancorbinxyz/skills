use parking::bays::{bays_needed, overlap, Stay};
use parking::charge::charge;
use parking::day::long_stay;
use parking::fine::fine_due;
use parking::permit::{covered, Permit};
use parking::receipt::{length, pounds};
use parking::season::season_ticket;
use parking::split::share;

fn stay(start: u32, end: u32) -> Stay {
    Stay { start, end }
}

#[test]
fn charges() {
    for (minutes, pence) in [(0, 0), (10, 0), (11, 250), (60, 250), (61, 500), (120, 500), (420, 1_750), (421, 1_800), (1_439, 1_800)] {
        assert_eq!(charge(minutes), pence, "{minutes} minutes");
    }
}

#[test]
fn long_stays() {
    for (minutes, pence) in [(5, 0), (1_440, 1_800), (1_450, 1_800), (1_451, 2_050), (2_880, 3_600), (2_950, 4_100)] {
        assert_eq!(long_stay(minutes), pence, "{minutes} minutes");
    }
}

#[test]
fn overlaps() {
    assert!(!overlap(stay(10, 20), stay(20, 30)));
    assert!(!overlap(stay(20, 30), stay(10, 20)));
    assert!(overlap(stay(10, 21), stay(20, 30)));
    assert!(overlap(stay(10, 40), stay(20, 30)));
    assert!(overlap(stay(20, 30), stay(10, 40)));
}

#[test]
fn bays() {
    assert_eq!(bays_needed(&[]), 0);
    assert_eq!(bays_needed(&[stay(10, 20), stay(20, 30), stay(30, 40)]), 1);
    assert_eq!(bays_needed(&[stay(20, 30), stay(10, 20)]), 1);
    assert_eq!(bays_needed(&[stay(10, 40), stay(20, 30), stay(25, 50)]), 3);
    assert_eq!(bays_needed(&[stay(5, 5), stay(1, 9)]), 1);
}

#[test]
fn fines() {
    for (day, pence) in [(0, 3_000), (14, 3_000), (15, 6_000), (27, 6_000), (28, 9_000)] {
        assert_eq!(fine_due(day), pence, "day {day}");
    }
}

#[test]
fn permits() {
    let permit = |from, until, suspended| Permit { plate: "ab12 cde".into(), from, until, suspended };
    assert!(covered(&[permit(10, 20, false)], "AB12CDE", 10));
    assert!(covered(&[permit(10, 20, false)], "AB12CDE", 20));
    assert!(!covered(&[permit(10, 20, false)], "AB12CDE", 9));
    assert!(!covered(&[permit(10, 20, false)], "AB12CDE", 21));
    assert!(!covered(&[permit(10, 20, true)], "AB12CDE", 15));
    assert!(covered(&[permit(10, 20, true), permit(1, 30, false)], "AB12CDE", 15));
    assert!(!covered(&[permit(10, 20, false)], "XY12CDE", 15));
}

#[test]
fn receipts() {
    for (pence, printed) in [(0, "£0.00"), (5, "£0.05"), (1_205, "£12.05"), (-40, "-£0.40"), (-1_205, "-£12.05")] {
        assert_eq!(pounds(pence), printed);
    }
    for (minutes, printed) in [(0, "0m"), (45, "45m"), (60, "1h"), (125, "2h 5m")] {
        assert_eq!(length(minutes), printed);
    }
}

#[test]
fn season_tickets() {
    for (months, pence) in [(1, 9_000), (5, 45_000), (6, 48_600), (11, 89_100), (12, 89_100), (13, 97_200), (24, 178_200)] {
        assert_eq!(season_ticket(months), pence, "{months} months");
    }
}

#[test]
fn shares() {
    assert_eq!(share(1_000, 3), [334, 333, 333]);
    assert_eq!(share(1_001, 3), [334, 334, 333]);
    assert_eq!(share(5, 0), Vec::<i64>::new());
}
