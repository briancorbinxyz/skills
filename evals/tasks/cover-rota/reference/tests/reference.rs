use depot::rota::{Cover, Rota};

fn rota(names: &[&str], covers: &[(&str, u32, u32)]) -> Rota {
    let covers = covers.iter().map(|&(name, from, to)| Cover { name: name.into(), from, to }).collect();
    Rota { names: names.iter().map(|n| n.to_string()).collect(), start: 5, shift: 10, covers }
}

#[test]
fn each_takes_a_shift_in_turn_from_the_start() {
    let rota = rota(&["Ana", "Ben"], &[]);
    assert_eq!([4, 5, 14, 15, 25].map(|at| rota.on_call(at)), [None, Some("Ana"), Some("Ana"), Some("Ben"), Some("Ana")]);
}

#[test]
fn the_cover_added_last_counts_until_it_ends() {
    let rota = rota(&["Ana"], &[("Cat", 0, 10), ("Dan", 8, 12)]);
    let found = [2, 5, 8, 11, 12].map(|at| rota.on_call(at));
    assert_eq!(found, [None, Some("Cat"), Some("Dan"), Some("Dan"), Some("Ana")]);
}

#[test]
fn a_change_is_someone_else() {
    assert_eq!(rota(&["Ana", "Ben"], &[]).next_change(6, 15), Some(15));
    assert_eq!(rota(&["Ana", "Ben"], &[]).next_change(6, 14), None);
    assert_eq!(rota(&["Ana"], &[]).next_change(6, 50), None);
}
