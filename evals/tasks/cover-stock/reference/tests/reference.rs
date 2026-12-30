use depot::stock::Stock;

fn stock(lots: &[(u32, u32, u32)]) -> Stock {
    let mut stock = Stock::default();
    for &(id, expires, count) in lots {
        stock.receive(id, expires, count);
    }
    stock
}

#[test]
fn a_lot_keeps_its_date() {
    let stock = stock(&[(1, 5, 1), (1, 90, 1)]);
    assert_eq!([stock.free(3), stock.free(4)], [2, 0]);
}

#[test]
fn all_of_it_can_be_held_and_no_more() {
    let mut stock = stock(&[(1, 9, 5)]);
    assert!(!stock.reserve(1, 6, 0));
    assert_eq!(stock.free(0), 5);
    assert!(stock.reserve(1, 5, 0));
}

#[test]
fn the_first_to_expire_goes_first() {
    let mut stock = stock(&[(4, 9, 5), (3, 9, 5), (5, 8, 5), (1, 3, 5)]);
    assert!(stock.reserve(1, 7, 2));
    assert_eq!(stock.ship(1), [(3, 2), (5, 5)]);
}

#[test]
fn whats_released_can_be_held_again_and_whats_shipped_cant() {
    let mut stock = stock(&[(1, 9, 5)]);
    stock.reserve(1, 3, 0);
    stock.reserve(2, 1, 0);
    assert_eq!((stock.release(1), stock.release(1), stock.free(0)), (3, 0, 4));
    assert_eq!((stock.ship(2), stock.ship(2)), (vec![(1, 1)], vec![]));
    assert_eq!((stock.release(2), stock.free(0)), (0, 4));
}

#[test]
fn a_lot_is_listed_once() {
    let mut stock = stock(&[(1, 9, 5)]);
    stock.reserve(1, 3, 0);
    stock.reserve(1, 1, 0);
    assert_eq!(stock.ship(1), [(1, 4)]);
}
