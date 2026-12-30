//! The page links under a list of parcels: `1 … 4 [5] 6 … 20`.

#[derive(Debug, Clone, PartialEq)]
pub enum Link {
    Page(usize),
    Here(usize),
    Gap,
}

/// How many pages a list takes. An empty list still has one.
pub fn count(items: usize, per_page: usize) -> usize {
    items.div_ceil(per_page.max(1)).max(1)
}

/// The links for a page: the first page, the last, this one and `around` on each side of it, with a
/// gap wherever pages are left out. A gap never stands for one page alone: that page is shown. A
/// page past the end is taken as the last, and page 0 as the first.
pub fn links(page: usize, pages: usize, around: usize) -> Vec<Link> {
    let page = page.clamp(1, pages.max(1));
    let from = page.saturating_sub(around).max(1);
    let to = (page + around).min(pages.max(1));
    let from = if from <= 3 { 1 } else { from };
    let to = if to + 2 >= pages { pages.max(1) } else { to };
    let mut links = Vec::new();
    if from > 1 {
        links.push(Link::Page(1));
        links.push(Link::Gap);
    }
    links.extend((from..=to).map(|n| if n == page { Link::Here(n) } else { Link::Page(n) }));
    if to < pages {
        links.push(Link::Gap);
        links.push(Link::Page(pages));
    }
    links
}
