//! Who's on call.

#[derive(Debug, Clone)]
pub struct Cover {
    pub name: String,
    pub from: u32,
    pub to: u32,
}

#[derive(Debug, Clone)]
pub struct Rota {
    pub names: Vec<String>,
    pub start: u32,
    pub shift: u32,
    pub covers: Vec<Cover>,
}

impl Rota {
    /// Who's on call at a time. The names take a shift each, in turn, from `start`. A cover takes the
    /// place of whoever's turn it is from its `from` until just before its `to`, and where two overlap,
    /// the one added last counts. Nobody's on call before `start`, cover or not.
    pub fn on_call(&self, at: u32) -> Option<&str> {
        if at < self.start || self.names.is_empty() {
            return None;
        }
        if let Some(cover) = self.covers.iter().rev().find(|c| c.from <= at && at < c.to) {
            return Some(&cover.name);
        }
        let turn = (at - self.start) / self.shift;
        Some(&self.names[turn as usize % self.names.len()])
    }

    /// The first time after `at` when someone else takes over, looking no further than `limit`
    /// inclusive. A change of shift that leaves the same person on call isn't one.
    pub fn next_change(&self, at: u32, limit: u32) -> Option<u32> {
        let now = self.on_call(at);
        (at + 1..=limit).find(|&time| self.on_call(time) != now)
    }
}
