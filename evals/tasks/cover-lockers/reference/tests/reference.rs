use depot::lockers::{Lockers, No};

const END: u32 = 3 * 1440;

#[test]
fn a_parcel_goes_in_the_smallest_it_fits() {
    let mut lockers = Lockers::new(&[9, 5, 5, 2]);
    assert_eq!(lockers.deposit(1, 5, 0, 0), Some(1));
    assert_eq!(lockers.deposit(1, 5, 0, 0), None);
    assert_eq!(lockers.deposit(2, 5, 0, 0), Some(2));
    assert_eq!(lockers.deposit(3, 10, 0, 0), None);
}

#[test]
fn its_held_to_the_last_minute() {
    let mut lockers = Lockers::new(&[1, 1]);
    lockers.deposit(1, 1, 7, 0);
    lockers.deposit(2, 1, 7, 0);
    assert_eq!(lockers.clear(END), []);
    assert_eq!(lockers.collect(1, 7, END), Ok(0));
    assert_eq!(lockers.collect(1, 7, END), Err(No::Unknown));
    assert_eq!(lockers.collect(2, 7, END + 1), Err(No::Expired));
}

#[test]
fn three_wrong_pins_lock_it_until_its_extended() {
    let mut lockers = Lockers::new(&[1]);
    lockers.deposit(1, 1, 7, 0);
    let found = [0; 3].map(|pin| lockers.collect(1, pin, 1));
    assert_eq!(found, [Err(No::WrongPin), Err(No::WrongPin), Err(No::Locked)]);
    assert_eq!(lockers.collect(1, 7, 1), Err(No::Locked));
    assert_eq!(lockers.collect(1, 7, END + 1), Err(No::Expired));
    assert!(lockers.extend(1, 1));
    assert_eq!(lockers.collect(1, 7, END + 1440), Ok(0));
}

#[test]
fn its_extended_once_and_before_it_expires() {
    let mut lockers = Lockers::new(&[1, 1]);
    lockers.deposit(1, 1, 7, 0);
    lockers.deposit(2, 1, 7, 0);
    assert!(lockers.extend(1, 5));
    assert!(!lockers.extend(1, 5));
    assert!(!lockers.extend(2, END + 1));
}

#[test]
fn the_first_to_expire_is_cleared_first() {
    let mut lockers = Lockers::new(&[1, 1]);
    lockers.deposit(1, 1, 7, 0);
    lockers.deposit(2, 1, 7, 0);
    lockers.extend(1, 0);
    assert_eq!(lockers.clear(END + 1441), [2, 1]);
}
