//! How long to wait before trying a delivery company's server again.

pub const FIRST: u64 = 500;
pub const LONGEST: u64 = 30_000;
pub const TRIES: u32 = 8;
pub const PATIENCE: u64 = 120_000;

/// The wait before try number `next`, in milliseconds, or None to give up. The first try is 1, and
/// has no wait.
///
/// The second try waits FIRST, and each one after it twice as long as the one before, up to LONGEST.
/// There are TRIES tries in all. A server can ask for a wait of its own: the longer of the two is
/// used, even past LONGEST. If it asks for more than PATIENCE, give up.
pub fn wait(next: u32, asked: Option<u64>) -> Option<u64> {
    if next > TRIES {
        return None;
    }
    if next <= 1 {
        return Some(0);
    }
    let ours = (FIRST << (next - 2)).min(LONGEST);
    match asked {
        Some(theirs) if theirs > PATIENCE => None,
        Some(theirs) => Some(ours.max(theirs)),
        None => Some(ours),
    }
}

/// The longest a delivery can take to fail, if every try takes `each` and the server never asks for
/// a wait: every try, and every wait between them.
pub fn worst(each: u64) -> u64 {
    (1..=TRIES).map(|next| each + wait(next, None).unwrap_or(0)).sum()
}
