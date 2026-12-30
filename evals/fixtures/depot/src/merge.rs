//! Two people's changes to a depot's settings, brought together.

use std::collections::{BTreeMap, BTreeSet};

pub type Settings = BTreeMap<String, String>;

/// Merges two edits of the same settings, and lists the keys they disagree on, in order.
///
/// A change only one side made is kept, whether it added, changed or removed the key. The same
/// change on both sides is no conflict. Where they differ, a side that set a value wins over one
/// that removed it; if both set one, `ours` wins. Either way the key is listed.
pub fn merge(base: &Settings, ours: &Settings, theirs: &Settings) -> (Settings, Vec<String>) {
    let keys: BTreeSet<&String> = base.keys().chain(ours.keys()).chain(theirs.keys()).collect();
    let mut merged = Settings::new();
    let mut conflicts = Vec::new();
    for key in keys {
        let (was, our, their) = (base.get(key), ours.get(key), theirs.get(key));
        let kept = if our == their {
            our
        } else if our == was {
            their
        } else if their == was {
            our
        } else {
            conflicts.push(key.clone());
            our.or(their)
        };
        if let Some(value) = kept {
            merged.insert(key.clone(), value.clone());
        }
    }
    (merged, conflicts)
}
