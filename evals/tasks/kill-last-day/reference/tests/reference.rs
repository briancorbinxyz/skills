#[test]
fn reference() {
    let permit = parking::permit::Permit { plate: "A1".into(), from: 1, until: 9, suspended: false };
    assert!(parking::permit::covered(&[permit], "a 1", 9));
}
