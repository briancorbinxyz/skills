//! The parcel lockers outside a depot.

pub const HELD: u32 = 3 * 1440;
pub const TRIES: u32 = 3;

#[derive(Debug, Clone, PartialEq)]
pub enum No {
    Unknown,
    Expired,
    Locked,
    WrongPin,
}

#[derive(Debug, Clone)]
struct Parcel {
    id: u32,
    pin: u16,
    until: u32,
    wrong: u32,
    extended: bool,
}

#[derive(Debug, Clone)]
pub struct Lockers {
    sizes: Vec<u32>,
    parcels: Vec<Option<Parcel>>,
}

impl Lockers {
    /// Empty lockers of these sizes, numbered from 0.
    pub fn new(sizes: &[u32]) -> Self {
        Lockers { sizes: sizes.to_vec(), parcels: vec![None; sizes.len()] }
    }

    /// Puts a parcel in the smallest empty locker it fits, the lowest numbered of those, and gives
    /// back its number. None if none fits, or the parcel is already in one.
    pub fn deposit(&mut self, id: u32, size: u32, pin: u16, now: u32) -> Option<usize> {
        if self.parcels.iter().flatten().any(|p| p.id == id) {
            return None;
        }
        let empty = (0..self.sizes.len()).filter(|&n| self.parcels[n].is_none() && self.sizes[n] >= size);
        let at = empty.min_by_key(|&n| (self.sizes[n], n))?;
        self.parcels[at] = Some(Parcel { id, pin, until: now + HELD, wrong: 0, extended: false });
        Some(at)
    }

    /// Opens a parcel's locker, empties it and gives back its number.
    ///
    /// It's held for HELD minutes, the last included, and after that it's expired, whatever the pin.
    /// TRIES wrong pins in a row lock it, and then the right one doesn't open it either. An expired
    /// parcel's tries aren't counted.
    pub fn collect(&mut self, id: u32, pin: u16, now: u32) -> Result<usize, No> {
        let at = self.find(id).ok_or(No::Unknown)?;
        let parcel = self.parcels[at].as_mut().ok_or(No::Unknown)?;
        if now > parcel.until {
            return Err(No::Expired);
        }
        if parcel.wrong >= TRIES {
            return Err(No::Locked);
        }
        if parcel.pin != pin {
            parcel.wrong += 1;
            return Err(if parcel.wrong == TRIES { No::Locked } else { No::WrongPin });
        }
        self.parcels[at] = None;
        Ok(at)
    }

    /// Holds a parcel a day longer than it was going to be, once, and unlocks it. False if it can't:
    /// it's been done before, or the parcel has expired or isn't there.
    pub fn extend(&mut self, id: u32, now: u32) -> bool {
        match self.parcels.iter_mut().flatten().find(|p| p.id == id) {
            Some(parcel) if !parcel.extended && now <= parcel.until => {
                parcel.until += 1440;
                parcel.wrong = 0;
                parcel.extended = true;
                true
            }
            _ => false,
        }
    }

    /// Takes out every expired parcel, and gives back their ids, the one that expired first first.
    pub fn clear(&mut self, now: u32) -> Vec<u32> {
        let mut gone = Vec::new();
        for held in &mut self.parcels {
            if held.as_ref().is_some_and(|p| now > p.until) {
                gone.extend(held.take().map(|p| (p.until, p.id)));
            }
        }
        gone.sort();
        gone.into_iter().map(|(_, id)| id).collect()
    }

    fn find(&self, id: u32) -> Option<usize> {
        self.parcels.iter().position(|p| p.as_ref().is_some_and(|p| p.id == id))
    }
}
