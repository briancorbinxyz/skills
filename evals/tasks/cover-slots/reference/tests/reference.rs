use depot::slots::free;

#[test]
fn bookings_come_in_any_order_and_overlap() {
    assert_eq!(free((0, 100), &[(50, 60), (10, 40), (20, 30)], 0, 1), [(0, 10), (40, 50), (60, 100)]);
}

#[test]
fn cleaning_is_after_and_not_before() {
    assert_eq!(free((0, 100), &[(40, 60)], 5, 1), [(0, 40), (65, 100)]);
}

#[test]
fn a_span_as_long_as_the_least_is_kept() {
    assert_eq!(free((0, 100), &[(10, 90)], 0, 10), [(0, 10), (90, 100)]);
    assert_eq!(free((0, 100), &[(10, 90)], 0, 11), []);
}

#[test]
fn a_booking_outside_hours_changes_nothing() {
    assert_eq!(free((10, 100), &[(0, 5), (150, 160)], 0, 1), [(10, 100)]);
}

#[test]
fn a_booking_of_no_length_isnt_one() {
    assert_eq!(free((0, 100), &[(50, 50)], 5, 1), [(0, 100)]);
}
