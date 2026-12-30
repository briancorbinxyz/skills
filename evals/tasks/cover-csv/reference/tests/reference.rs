use depot::csv::{read, Wrong};

fn check(text: &str, rows: &[&[&str]]) {
    let rows: Vec<Vec<String>> = rows.iter().map(|r| r.iter().map(|f| f.to_string()).collect()).collect();
    assert_eq!(read(text), Ok(rows), "{text:?}");
}

#[test]
fn a_quoted_field_holds_anything() {
    check("\"a,\nb\",c\n\"d\"\ne", &[&["a,\nb", "c"], &["d"], &["e"]]);
    check("\"say \"\"hi\"\"\"", &[&["say \"hi\""]]);
}

#[test]
fn a_row_ends_either_way() {
    check("a\r\n\"b\"\r\nc\rd", &[&["a"], &["b"], &["c\rd"]]);
}

#[test]
fn an_empty_field_isnt_an_empty_line() {
    check("a,\n\n\"\"\n,", &[&["a", ""], &[""], &["", ""]]);
}

#[test]
fn spaces_are_kept() {
    check(" a , b ", &[&[" a ", " b "]]);
}

#[test]
fn a_mistake_says_its_line() {
    assert_eq!(read("a\n\"b\nc"), Err(Wrong::Open(2)));
    assert_eq!(read("a\nb\"c"), Err(Wrong::Stray(2)));
    assert_eq!(read("\"a\nb\"\n\"c\"d"), Err(Wrong::Stray(3)));
}
