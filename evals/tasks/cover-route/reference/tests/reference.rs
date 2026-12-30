use depot::route::{latest_start, plan, Stop};

fn stop(drive: u32, opens: u32, closes: u32, work: u32) -> Stop {
    Stop { drive, opens, closes, work }
}

fn arrivals(stops: &[Stop]) -> Vec<u32> {
    plan(0, stops).iter().map(|visit| visit.arrives).collect()
}

#[test]
fn a_rest_comes_before_the_leg_that_would_pass_the_limit() {
    let leg = |drive| stop(drive, 0, 9_999, 0);
    assert_eq!(arrivals(&[leg(200), leg(70), leg(1)]), [200, 270, 316]);
    assert_eq!(arrivals(&[leg(200), leg(200), leg(70), leg(10)]), [200, 445, 515, 570]);
}

#[test]
fn a_long_enough_wait_is_a_rest_and_work_isnt() {
    let after = |opens, work| arrivals(&[stop(200, opens, 9_999, work), stop(200, 0, 9_999, 0)])[1];
    assert_eq!(after(245, 0), 445);
    assert_eq!(after(244, 0), 244 + 45 + 200);
    assert_eq!(after(0, 60), 260 + 45 + 200);
}

#[test]
fn a_visit_is_late_by_when_it_starts() {
    let late = |closes| plan(0, &[stop(30, 0, closes, 10)])[0].late;
    assert_eq!([late(29), late(30), late(35)], [true, false, false]);
}

#[test]
fn the_latest_start_is_the_last_with_none_late() {
    let stops = [stop(30, 0, 100, 10)];
    assert_eq!(latest_start(500, &stops), Some(70));
    assert_eq!(latest_start(50, &stops), Some(50));
    assert_eq!(latest_start(50, &[stop(30, 0, 20, 0)]), None);
}
