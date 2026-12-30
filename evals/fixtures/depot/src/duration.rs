//! Durations as people type them into the rota: `2d`, `1h30m`, `90m`.

#[derive(Debug, Clone, PartialEq)]
pub enum Wrong {
    Empty,
    NoNumber(char),
    NoUnit,
    Unknown(char),
    OutOfOrder(char),
    TooBig(char),
}

/// Minutes in a duration of days, hours and minutes.
///
/// The units come largest first, and each at most once. The first number can be any size; after a
/// larger unit, hours stop at 23 and minutes at 59. Spaces around the whole are fine, and inside it
/// aren't.
pub fn parse(text: &str) -> Result<u32, Wrong> {
    let text = text.trim();
    if text.is_empty() {
        return Err(Wrong::Empty);
    }
    let (mut total, mut number, mut last) = (0u32, None::<u32>, u32::MAX);
    for c in text.chars() {
        if let Some(digit) = c.to_digit(10) {
            number = Some(number.unwrap_or(0).saturating_mul(10).saturating_add(digit));
            continue;
        }
        let (size, most) = match c {
            'd' => (1440, u32::MAX),
            'h' => (60, 23),
            'm' => (1, 59),
            _ => return Err(Wrong::Unknown(c)),
        };
        let count = number.take().ok_or(Wrong::NoNumber(c))?;
        if size >= last {
            return Err(Wrong::OutOfOrder(c));
        }
        if last != u32::MAX && count > most {
            return Err(Wrong::TooBig(c));
        }
        total = total.saturating_add(count.saturating_mul(size));
        last = size;
    }
    if number.is_some() {
        return Err(Wrong::NoUnit);
    }
    Ok(total)
}

/// The shortest way to type a number of minutes: units that are 0 are left out, and nothing at all
/// is `0m`.
pub fn show(minutes: u32) -> String {
    let parts = [(minutes / 1440, 'd'), (minutes % 1440 / 60, 'h'), (minutes % 60, 'm')];
    let text: String = parts.iter().filter(|(n, _)| *n > 0).map(|(n, unit)| format!("{n}{unit}")).collect();
    if text.is_empty() { "0m".into() } else { text }
}
