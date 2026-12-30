//! Patterns for the files a depot's scanner uploads: `scans/*/[0-9]?.txt`.

/// Whether a pattern matches the whole of a path.
///
/// `?` is any one character and `*` any number of them, none included, but neither matches a `/`.
/// `**` matches any number of characters, `/` included. `[abc]` is one of those characters, `[a-c]`
/// one in that range, ends included, and `[!abc]` one that isn't there; none of them matches a `/`.
/// A `]` right after the opening is one of the characters. A `[` that's never closed is just a `[`.
/// `\` makes the character after it plain.
pub fn matches(pattern: &str, path: &str) -> bool {
    let (pattern, path): (Vec<char>, Vec<char>) = (pattern.chars().collect(), path.chars().collect());
    from(&pattern, &path)
}

fn from(pattern: &[char], path: &[char]) -> bool {
    match pattern {
        [] => path.is_empty(),
        ['*', '*', rest @ ..] => (0..=path.len()).any(|n| from(rest, &path[n..])),
        ['*', rest @ ..] => {
            let most = path.iter().position(|&c| c == '/').unwrap_or(path.len());
            (0..=most).any(|n| from(rest, &path[n..]))
        }
        ['?', rest @ ..] => !path.is_empty() && path[0] != '/' && from(rest, &path[1..]),
        ['\\', plain, rest @ ..] => path.first() == Some(plain) && from(rest, &path[1..]),
        ['[', inside @ ..] => match set(inside) {
            Some((not, chars, rest)) => {
                !path.is_empty() && path[0] != '/' && has(chars, path[0]) != not && from(rest, &path[1..])
            }
            None => path.first() == Some(&'[') && from(inside, &path[1..]),
        },
        [plain, rest @ ..] => path.first() == Some(plain) && from(rest, &path[1..]),
    }
}

/// A set's characters, whether it's the ones that aren't there, and the pattern after it.
fn set(inside: &[char]) -> Option<(bool, &[char], &[char])> {
    let not = inside.first() == Some(&'!');
    let chars = &inside[usize::from(not)..];
    let end = 1 + chars.iter().skip(1).position(|&c| c == ']')?;
    Some((not, &chars[..end], &chars[end + 1..]))
}

fn has(chars: &[char], c: char) -> bool {
    match chars {
        [low, '-', high, rest @ ..] => (*low <= c && c <= *high) || has(rest, c),
        [one, rest @ ..] => *one == c || has(rest, c),
        [] => false,
    }
}
