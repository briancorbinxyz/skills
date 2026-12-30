use depot::allocate::{allocate, Invoice, Share};
use depot::bucket::Bucket;
use depot::cache::Cache;
use depot::calendar::{arrives, Service};
use depot::csv;
use depot::glob::matches;
use depot::lockers::Lockers;
use depot::merge::{merge, Settings};
use depot::pages::{count, links, Link};
use depot::postage::{postage, Parcel};
use depot::rota::Rota;
use depot::route::{plan, Stop};
use depot::stock::Stock;
use depot::{backoff, duration, slots};

#[test]
fn a_payment_settles_an_invoice() {
    let invoice = Invoice { id: 1, due: 10, owed: 500, fees: 0, disputed: false };
    assert_eq!(allocate(500, &[invoice]), (vec![Share { id: 1, fees: 0, owed: 500 }], 0));
}

#[test]
fn the_second_try_waits_half_a_second() {
    assert_eq!(backoff::wait(2, None), Some(500));
}

#[test]
fn a_full_bucket_can_be_taken_from() {
    let mut bucket = Bucket::new(5, 100, 0);
    assert_eq!(bucket.take(2, 0), Ok(()));
    assert_eq!(bucket.tokens(), 3);
}

#[test]
fn what_is_put_can_be_got() {
    let mut cache = Cache::new(2, 60);
    cache.put("SW1A", "Westminster", 0);
    assert_eq!(cache.get("SW1A", 1), Some("Westminster".into()));
}

#[test]
fn a_duration_is_read() {
    assert_eq!(duration::parse("1h30m"), Ok(90));
    assert_eq!(duration::show(90), "1h30m");
}

#[test]
fn one_sides_change_is_kept() {
    let base = Settings::from([("bays".into(), "4".into())]);
    let ours = Settings::from([("bays".into(), "6".into())]);
    assert_eq!(merge(&base, &ours, &base), (ours.clone(), vec![]));
}

#[test]
fn a_short_list_shows_every_page() {
    assert_eq!(count(20, 10), 2);
    assert_eq!(links(1, 2, 1), [Link::Here(1), Link::Page(2)]);
}

#[test]
fn a_small_parcel_costs_the_first_band() {
    let parcel = Parcel { grams: 500, size: (10, 10, 10), remote: false };
    assert_eq!(postage(&[parcel], 1_000, 0), Some(350));
}

#[test]
fn the_first_name_starts() {
    let rota = Rota { names: vec!["Ana".into(), "Ben".into()], start: 0, shift: 10, covers: vec![] };
    assert_eq!(rota.on_call(5), Some("Ana"));
}

#[test]
fn a_booking_splits_the_day() {
    assert_eq!(slots::free((0, 100), &[(40, 60)], 0, 1), [(0, 40), (60, 100)]);
}

#[test]
fn an_order_arrives_the_next_day() {
    assert_eq!(arrives(0, 600, 1, Service::Standard, &[]), 1);
}

#[test]
fn a_file_has_rows() {
    assert_eq!(csv::read("a,b\nc,d\n"), Ok(vec![vec!["a".into(), "b".into()], vec!["c".into(), "d".into()]]));
}

#[test]
fn a_star_matches_a_name() {
    assert!(matches("*.txt", "one.txt"));
}

#[test]
fn a_parcel_can_be_collected() {
    let mut lockers = Lockers::new(&[2, 3]);
    assert_eq!(lockers.deposit(7, 1, 1234, 0), Some(0));
    assert_eq!(lockers.collect(7, 1234, 60), Ok(0));
}

#[test]
fn a_stop_is_reached_and_left() {
    let visits = plan(0, &[Stop { drive: 30, opens: 0, closes: 600, work: 10 }]);
    assert_eq!((visits[0].arrives, visits[0].leaves), (30, 40));
}

#[test]
fn stock_can_be_reserved() {
    let mut stock = Stock::default();
    stock.receive(1, 30, 10);
    assert!(stock.reserve(100, 4, 0));
    assert_eq!(stock.free(0), 6);
}
