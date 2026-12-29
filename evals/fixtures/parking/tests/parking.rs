use parking::bays::{bays_needed, overlap, Stay};
use parking::charge::charge;
use parking::day::long_stay;
use parking::fine::fine_due;
use parking::permit::{covered, Permit};
use parking::receipt::{length, pounds};
use parking::season::season_ticket;
use parking::split::share;

#[test]
fn a_short_stop_is_free() {
    assert_eq!(charge(5), 0);
}

#[test]
fn a_stay_is_charged() {
    assert!(charge(90) > 0);
}

#[test]
fn a_weekend_costs_more_than_a_day() {
    assert!(long_stay(2_900) > long_stay(600));
}

#[test]
fn cars_at_different_times_share_a_bay() {
    let (morning, evening) = (Stay { start: 480, end: 600 }, Stay { start: 1_000, end: 1_100 });
    assert!(!overlap(morning, evening));
    assert_eq!(bays_needed(&[morning, evening]), 1);
}

#[test]
fn a_fine_paid_quickly_is_halved() {
    assert_eq!(fine_due(3), 3_000);
}

#[test]
fn a_fine_paid_late_costs_more() {
    assert!(fine_due(60) > fine_due(20));
}

#[test]
fn a_permit_covers_its_car() {
    let permit = Permit { plate: "AB12 CDE".into(), from: 10, until: 20, suspended: false };
    assert!(covered(&[permit], "AB12 CDE", 15));
}

#[test]
fn a_receipt_reads_well() {
    assert_eq!(pounds(1_250), "£12.50");
    assert_eq!(length(120), "2h");
}

#[test]
fn a_season_ticket_has_a_price() {
    assert!(season_ticket(3) > 0);
}

#[test]
fn shares_add_up() {
    assert_eq!(share(900, 3).iter().sum::<i64>(), 900);
}
