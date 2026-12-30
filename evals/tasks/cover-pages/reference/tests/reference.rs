use depot::pages::{count, links, Link};

fn shown(page: usize, pages: usize, around: usize) -> String {
    let text = |link: &Link| match link {
        Link::Page(n) => n.to_string(),
        Link::Here(n) => format!("[{n}]"),
        Link::Gap => "-".into(),
    };
    links(page, pages, around).iter().map(text).collect::<Vec<_>>().join(" ")
}

#[test]
fn an_empty_list_has_a_page() {
    assert_eq!([count(0, 10), count(10, 10), count(11, 10)], [1, 1, 2]);
}

#[test]
fn a_gap_stands_for_two_pages_or_more() {
    assert_eq!(shown(5, 20, 1), "1 - 4 [5] 6 - 20");
    assert_eq!(shown(4, 20, 1), "1 2 3 [4] 5 - 20");
    assert_eq!(shown(17, 20, 1), "1 - 16 [17] 18 19 20");
    assert_eq!(shown(16, 20, 1), "1 - 15 [16] 17 - 20");
    assert_eq!(shown(10, 20, 2), "1 - 8 9 [10] 11 12 - 20");
}

#[test]
fn a_page_that_isnt_there_is_the_nearest() {
    assert_eq!(shown(0, 3, 1), "[1] 2 3");
    assert_eq!(shown(9, 3, 1), "1 2 [3]");
}
