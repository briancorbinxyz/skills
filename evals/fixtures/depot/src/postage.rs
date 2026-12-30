//! What a parcel costs to send.

/// Grams up to and including each band's limit, and its price.
const BANDS: [(u32, i64); 4] = [(1_000, 350), (5_000, 620), (10_000, 980), (20_000, 1_450)];
const REMOTE: i64 = 400;
const FREE_OVER: i64 = 5_000;

#[derive(Debug, Clone)]
pub struct Parcel {
    pub grams: u32,
    /// Length, width and height, in centimetres.
    pub size: (u32, u32, u32),
    pub remote: bool,
}

/// The weight a parcel is charged at: what it weighs, or what its size counts as, if that's more.
/// Every 5 cubic centimetres counts as a gram, and part of a gram as a whole one.
pub fn charged(parcel: &Parcel) -> u32 {
    let (length, width, height) = parcel.size;
    parcel.grams.max((length * width * height).div_ceil(5))
}

/// The postage for an order's parcels, or None if any of them is too heavy to send.
///
/// Each parcel is priced by its band. An order going anywhere remote pays REMOTE once, however many
/// of its parcels do. Goods worth FREE_OVER or more, once the discount is off, go free, but the
/// remote charge is still paid. No parcels cost nothing.
pub fn postage(parcels: &[Parcel], goods: i64, discount: i64) -> Option<i64> {
    let mut total = 0;
    for parcel in parcels {
        let weight = charged(parcel);
        total += BANDS.iter().find(|(limit, _)| weight <= *limit)?.1;
    }
    if goods - discount >= FREE_OVER {
        total = 0;
    }
    if parcels.iter().any(|p| p.remote) {
        total += REMOTE;
    }
    Some(total)
}
