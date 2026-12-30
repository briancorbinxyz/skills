use depot::postage::{charged, postage, Parcel};

fn parcel(grams: u32, remote: bool) -> Parcel {
    Parcel { grams, size: (1, 1, 1), remote }
}

#[test]
fn a_big_light_parcel_is_charged_by_size() {
    assert_eq!(charged(&Parcel { grams: 10, size: (3, 3, 4), remote: false }), 8.max(10));
    assert_eq!(charged(&Parcel { grams: 1, size: (3, 3, 4), remote: false }), 8);
}

#[test]
fn a_band_includes_its_limit() {
    let price = |grams| postage(&[parcel(grams, false)], 0, 0);
    assert_eq!([price(1_000), price(1_001), price(20_000), price(20_001)], [Some(350), Some(620), Some(1_450), None]);
}

#[test]
fn remote_is_paid_once_if_any_parcel_is() {
    assert_eq!(postage(&[parcel(1, true), parcel(1, false)], 0, 0), Some(1_100));
    assert_eq!(postage(&[parcel(1, true), parcel(1, true)], 0, 0), Some(1_100));
    assert_eq!(postage(&[], 0, 0), Some(0));
}

#[test]
fn enough_goods_after_the_discount_go_free() {
    assert_eq!(postage(&[parcel(1, false)], 5_500, 500), Some(0));
    assert_eq!(postage(&[parcel(1, false)], 5_499, 500), Some(350));
    assert_eq!(postage(&[parcel(1, true)], 5_000, 0), Some(400));
    assert_eq!(postage(&[parcel(20_001, false)], 5_000, 0), None);
}
