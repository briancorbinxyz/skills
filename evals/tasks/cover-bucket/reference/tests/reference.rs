use depot::bucket::Bucket;

#[test]
fn all_of_it_can_be_taken_and_never_more() {
    let mut bucket = Bucket::new(5, 100, 0);
    assert_eq!(bucket.take(6, 0), Err(None));
    assert_eq!(bucket.take(5, 0), Ok(()));
    assert_eq!(bucket.tokens(), 0);
}

#[test]
fn a_refusal_takes_nothing_and_says_how_long() {
    let mut bucket = Bucket::new(5, 100, 0);
    bucket.take(4, 0).unwrap();
    assert_eq!(bucket.take(3, 30), Err(Some(170)));
    assert_eq!(bucket.tokens(), 1);
}

#[test]
fn part_of_a_tokens_time_counts_towards_the_next() {
    let mut bucket = Bucket::new(5, 100, 0);
    bucket.take(5, 0).unwrap();
    assert_eq!(bucket.take(1, 150), Ok(()));
    assert_eq!(bucket.take(1, 200), Ok(()));
}

#[test]
fn a_full_bucket_saves_up_nothing() {
    for now in [250, 950] {
        let mut bucket = Bucket::new(5, 100, 0);
        bucket.take(2, 0).unwrap();
        bucket.take(5, now).unwrap();
        assert_eq!(bucket.take(1, now + 60), Err(Some(40)));
    }
}

#[test]
fn a_clock_that_goes_back_changes_nothing() {
    let mut bucket = Bucket::new(5, 100, 1_000);
    bucket.take(1, 500).unwrap();
    assert_eq!(bucket.tokens(), 4);
    bucket.take(4, 1_000).unwrap();
    assert_eq!(bucket.take(1, 600).is_err(), true);
    assert_eq!(bucket.tokens(), 0);
}
