use depot::backoff::{wait, worst};

#[test]
fn each_wait_is_twice_the_last_up_to_the_longest() {
    let waits: Vec<Option<u64>> = (1..=9).map(|n| wait(n, None)).collect();
    let expected = [0, 500, 1_000, 2_000, 4_000, 8_000, 16_000, 30_000].map(Some);
    assert_eq!(waits[..8], expected);
    assert_eq!(waits[8], None);
}

#[test]
fn the_longer_of_the_two_waits_is_used() {
    assert_eq!(wait(4, Some(100)), Some(2_000));
    assert_eq!(wait(4, Some(60_000)), Some(60_000));
    assert_eq!(wait(4, Some(120_000)), Some(120_000));
    assert_eq!(wait(4, Some(120_001)), None);
}

#[test]
fn the_worst_is_every_try_and_every_wait() {
    assert_eq!(worst(100), 800 + 61_500);
}
