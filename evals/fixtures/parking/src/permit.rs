/// A resident's permit: good from `from` to `until`, both days included, unless it's suspended.
#[derive(Clone, Debug)]
pub struct Permit {
    pub plate: String,
    pub from: u32,
    pub until: u32,
    pub suspended: bool,
}

/// A plate as it's compared: in capitals, with no spaces.
pub fn plate(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).flat_map(char::to_uppercase).collect()
}

/// Whether any permit covers the car today.
pub fn covered(permits: &[Permit], car: &str, today: u32) -> bool {
    permits.iter().any(|permit| {
        !permit.suspended
            && plate(&permit.plate) == plate(car)
            && permit.from <= today
            && today <= permit.until
    })
}
