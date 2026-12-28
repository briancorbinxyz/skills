#[test]
fn reference() {
    assert_eq!(parking::split::share(1_000, 3), [334, 333, 333]);
}
