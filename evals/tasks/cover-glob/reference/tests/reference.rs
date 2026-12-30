use depot::glob::matches;

fn check(pattern: &str, yes: &[&str], no: &[&str]) {
    for path in yes {
        assert!(matches(pattern, path), "{pattern} {path}");
    }
    for path in no {
        assert!(!matches(pattern, path), "{pattern} {path}");
    }
}

#[test]
fn stars_match_any_number_and_one_star_stays_in_its_folder() {
    check("a*b", &["ab", "axxb"], &["a/b", "axb/"]);
    check("*b", &[], &["/b"]);
    check("a**b", &["ab", "a/x/b"], &["a/c"]);
}

#[test]
fn a_question_is_one_character() {
    check("a?", &["ab"], &["a", "abc", "a/"]);
}

#[test]
fn a_set_is_one_of_its_characters() {
    check("[a-cx-z_]", &["a", "b", "c", "x", "z", "_"], &["d", "-", ""]);
    check("[!a-c]", &["d"], &["a", "c", "/"]);
    check("[]a]", &["]", "a"], &["b"]);
    check("[ab", &["[ab"], &["a", "xab"]);
}

#[test]
fn a_backslash_makes_the_next_plain() {
    check("a\\*", &["a*"], &["ab", "a\\b", "a\\*"]);
}
