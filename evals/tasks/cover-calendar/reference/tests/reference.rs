use depot::calendar::{arrives, late, Service::*};

#[test]
fn before_the_cut_off_is_today() {
    assert_eq!(arrives(0, 1_019, 0, Standard, &[]), 0);
    assert_eq!(arrives(0, 1_020, 0, Standard, &[]), 1);
    assert_eq!(arrives(4, 1_020, 0, Standard, &[]), 7);
}

#[test]
fn a_day_off_is_taken_on_the_next_working_day_whatever_the_time() {
    assert_eq!(arrives(5, 1_100, 0, Standard, &[]), 7);
    assert_eq!(arrives(6, 1_100, 0, Standard, &[]), 7);
    assert_eq!(arrives(8, 1_100, 0, Standard, &[8]), 9);
}

#[test]
fn days_off_arent_counted_on_the_way() {
    assert_eq!(arrives(4, 0, 1, Standard, &[]), 7);
    assert_eq!(arrives(4, 0, 1, Standard, &[7]), 8);
    assert_eq!(arrives(4, 0, 1, Express, &[]), 5);
    assert_eq!(arrives(4, 0, 2, Express, &[]), 7);
}

#[test]
fn late_counts_working_days_only() {
    assert_eq!(late(4, 8, Standard, &[]), 2);
    assert_eq!(late(4, 8, Express, &[7]), 2);
    assert_eq!(late(4, 4, Standard, &[]), 0);
    assert_eq!(late(4, 2, Standard, &[]), 0);
}
