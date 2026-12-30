//! Reads the spreadsheets customers send us.

use std::mem::take;

#[derive(Debug, Clone, PartialEq)]
pub enum Wrong {
    /// A quote that's never closed, and the line it opened on.
    Open(usize),
    /// A quote inside a plain field, or text after a closing quote, and its line.
    Stray(usize),
}

/// The rows of a comma-separated file. Lines are counted from 1.
///
/// A field in quotes can hold commas and new lines, and two quotes in it stand for one. A row ends
/// with `\n` or `\r\n`, and the last needn't. A `\r` anywhere else is text. An empty line is no row
/// at all, but a line of just `""` is a row with one empty field. Spaces are kept.
pub fn read(text: &str) -> Result<Vec<Vec<String>>, Wrong> {
    let (mut rows, mut row, mut field) = (Vec::new(), Vec::new(), String::new());
    let (mut quoted, mut line) = (false, 1);
    let mut chars = text.chars().peekable();
    loop {
        match chars.next() {
            Some('"') if field.is_empty() => {
                quoted = true;
                let opened = line;
                loop {
                    match chars.next() {
                        None => return Err(Wrong::Open(opened)),
                        Some('"') if chars.peek() == Some(&'"') => field.extend(chars.next()),
                        Some('"') => break,
                        Some(c) => {
                            line += usize::from(c == '\n');
                            field.push(c);
                        }
                    }
                }
            }
            Some(',') => {
                row.push(take(&mut field));
                quoted = false;
            }
            Some('\r') if chars.peek() == Some(&'\n') => {}
            end @ (None | Some('\n')) => {
                if quoted || !field.is_empty() || !row.is_empty() {
                    row.push(take(&mut field));
                    rows.push(take(&mut row));
                }
                if end.is_none() {
                    return Ok(rows);
                }
                quoted = false;
                line += 1;
            }
            Some(c) if quoted || c == '"' => return Err(Wrong::Stray(line)),
            Some(c) => field.push(c),
        }
    }
}
