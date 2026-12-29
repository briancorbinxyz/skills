#[test]
fn reference() {
    let stay = |start, end| parking::bays::Stay { start, end };
    assert_eq!(parking::bays::bays_needed(&[stay(20, 30), stay(10, 20)]), 1);
}
