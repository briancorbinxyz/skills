/// A charge shared between the people in a car: as even as pence allow, the odd pence going one
/// each to the first of them. Nobody to share it gives an empty list.
pub fn share(amount: i64, people: u32) -> Vec<i64> {
    if people == 0 {
        return Vec::new();
    }
    let people = people as i64;
    let (each, odd) = (amount / people, amount % people);
    (0..people).map(|person| each + i64::from(person < odd)).collect()
}
