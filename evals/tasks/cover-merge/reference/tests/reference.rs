use depot::merge::{merge, Settings};

fn settings(all: &[(&str, &str)]) -> Settings {
    all.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn check(base: &[(&str, &str)], ours: &[(&str, &str)], theirs: &[(&str, &str)], merged: &[(&str, &str)], listed: &[&str]) {
    let (found, conflicts) = merge(&settings(base), &settings(ours), &settings(theirs));
    assert_eq!((found, conflicts), (settings(merged), listed.iter().map(|k| k.to_string()).collect()));
}

#[test]
fn a_change_one_side_made_is_kept() {
    check(&[], &[("a", "1")], &[("b", "2")], &[("a", "1"), ("b", "2")], &[]);
    check(&[("a", "1"), ("b", "2")], &[("b", "2")], &[("a", "1")], &[], &[]);
}

#[test]
fn the_same_change_twice_is_no_conflict() {
    check(&[], &[("a", "1")], &[("a", "1")], &[("a", "1")], &[]);
}

#[test]
fn a_conflict_is_settled_and_listed() {
    check(&[("a", "0")], &[("a", "1")], &[("a", "2")], &[("a", "1")], &["a"]);
    check(&[], &[("a", "1")], &[("a", "2")], &[("a", "1")], &["a"]);
    check(&[("a", "0")], &[], &[("a", "2")], &[("a", "2")], &["a"]);
}
