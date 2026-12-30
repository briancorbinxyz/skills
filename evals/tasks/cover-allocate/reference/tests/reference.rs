use depot::allocate::{allocate, Invoice, Share};

fn invoice(id: u32, due: u32, owed: i64, fees: i64, disputed: bool) -> Invoice {
    Invoice { id, due, owed, fees, disputed }
}

#[test]
fn due_first_is_paid_first_then_the_lower_id() {
    let all = [invoice(3, 5, 10, 0, false), invoice(2, 5, 10, 0, false), invoice(9, 1, 10, 0, false)];
    let ids: Vec<u32> = allocate(30, &all).0.iter().map(|s| s.id).collect();
    assert_eq!(ids, [9, 2, 3]);
}

#[test]
fn fees_come_before_whats_owed() {
    let all = [invoice(1, 1, 100, 20, false), invoice(2, 2, 100, 0, false)];
    assert_eq!(allocate(15, &all), (vec![Share { id: 1, fees: 15, owed: 0 }], 0));
    assert_eq!(allocate(50, &all), (vec![Share { id: 1, fees: 20, owed: 30 }], 0));
    assert_eq!(allocate(230, &all).1, 10);
}

#[test]
fn a_disputed_invoice_is_paid_only_when_its_alone() {
    let odd = invoice(1, 1, 100, 0, true);
    assert_eq!(allocate(40, &[odd.clone()]), (vec![Share { id: 1, fees: 0, owed: 40 }], 0));
    assert_eq!(allocate(150, &[odd, invoice(2, 2, 100, 0, false)]), (vec![Share { id: 2, fees: 0, owed: 100 }], 50));
}
