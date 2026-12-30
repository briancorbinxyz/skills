use depot::duration::{parse, show, Wrong};

#[test]
fn the_first_number_can_be_any_size() {
    assert_eq!(parse("90m"), Ok(90));
    assert_eq!(parse("48h"), Ok(2_880));
    assert_eq!(parse(" 2d23h59m "), Ok(4_319));
}

#[test]
fn a_mistake_is_named() {
    assert_eq!(parse("1d24h"), Err(Wrong::TooBig('h')));
    assert_eq!(parse("1h60m"), Err(Wrong::TooBig('m')));
    assert_eq!(parse("1h2h"), Err(Wrong::OutOfOrder('h')));
    assert_eq!(parse("1h30"), Err(Wrong::NoUnit));
    assert_eq!(parse("h"), Err(Wrong::NoNumber('h')));
    assert_eq!(parse("1w"), Err(Wrong::Unknown('w')));
    assert_eq!(parse("  "), Err(Wrong::Empty));
}

#[test]
fn units_that_are_none_are_left_out() {
    assert_eq!([0, 60, 1_440, 1_501].map(show), ["0m", "1h", "1d", "1d1h1m"]);
}
