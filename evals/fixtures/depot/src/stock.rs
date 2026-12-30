//! What's on the shelves, and which orders it's promised to.

/// How many days a lot must have left, after the day it's reserved, for a customer to be sent it.
pub const KEEPS: u32 = 2;

#[derive(Debug, Clone)]
struct Lot {
    id: u32,
    expires: u32,
    count: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Stock {
    lots: Vec<Lot>,
    // The order, the lot and how many.
    held: Vec<(u32, u32, u32)>,
}

impl Stock {
    /// Adds to a lot, or starts it. A lot that's there keeps the date it has.
    pub fn receive(&mut self, id: u32, expires: u32, count: u32) {
        match self.lots.iter_mut().find(|lot| lot.id == id) {
            Some(lot) => lot.count += count,
            None => self.lots.push(Lot { id, expires, count }),
        }
    }

    /// How many could be reserved on a day: those not held for an order, in lots that expire KEEPS
    /// days later or after that.
    pub fn free(&self, day: u32) -> u32 {
        self.lots.iter().filter(|lot| lot.expires >= day + KEEPS).map(|lot| lot.count).sum()
    }

    /// Holds a number for an order, on top of any it has, or none at all if there aren't enough. The
    /// lot that expires first is used first, and of two that expire together, the lower id.
    pub fn reserve(&mut self, order: u32, count: u32, day: u32) -> bool {
        if count > self.free(day) {
            return false;
        }
        self.lots.sort_by_key(|lot| (lot.expires, lot.id));
        let mut left = count;
        for lot in self.lots.iter_mut().filter(|lot| lot.expires >= day + KEEPS) {
            let taken = left.min(lot.count);
            if taken > 0 {
                lot.count -= taken;
                left -= taken;
                self.held.push((order, lot.id, taken));
            }
        }
        true
    }

    /// Puts back what an order holds, each in the lot it came from, and says how many that was.
    pub fn release(&mut self, order: u32) -> u32 {
        let mut back = 0;
        for &(_, id, count) in self.held.iter().filter(|held| held.0 == order) {
            if let Some(lot) = self.lots.iter_mut().find(|lot| lot.id == id) {
                lot.count += count;
            }
            back += count;
        }
        self.held.retain(|held| held.0 != order);
        back
    }

    /// Sends an order what it holds: the lots and how many of each, by lot id, each lot once. They're
    /// gone for good.
    pub fn ship(&mut self, order: u32) -> Vec<(u32, u32)> {
        let mut sent: Vec<(u32, u32)> = Vec::new();
        for &(_, id, count) in self.held.iter().filter(|held| held.0 == order) {
            match sent.iter_mut().find(|(lot, _)| *lot == id) {
                Some((_, total)) => *total += count,
                None => sent.push((id, count)),
            }
        }
        self.held.retain(|held| held.0 != order);
        sent.sort();
        sent
    }
}
