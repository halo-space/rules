//! Strict UTF-8 records. Quoted line breaks belong to the same spreadsheet row.
use crate::Error;

const MAX_COLUMNS: usize = 256;

pub struct Reader<'a> {
    rest: &'a str,
    row: usize,
}

impl<'a> Reader<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            rest: text.strip_prefix('\u{feff}').unwrap_or(text),
            row: 0,
        }
    }

    pub fn next(&mut self) -> Result<Option<Vec<String>>, Error> {
        if self.rest.is_empty() {
            return Ok(None);
        }
        self.row += 1;
        let mut cells = Vec::new();
        loop {
            let column = cells.len() + 1;
            let fail = |message| Error::new(message).at(self.row, column);
            if column > MAX_COLUMNS {
                return Err(
                    Error::new(format!("too many columns (maximum {MAX_COLUMNS})"))
                        .at(self.row, column),
                );
            }
            let (field, rest) = field(self.rest).map_err(fail)?;
            cells.push(field);
            if let Some(tail) = rest.strip_prefix(',') {
                self.rest = tail;
            } else {
                self.rest = rest
                    .strip_prefix("\r\n")
                    .or_else(|| rest.strip_prefix(['\n', '\r']))
                    .unwrap_or(rest);
                return Ok(Some(cells));
            }
        }
    }
}

fn field(input: &str) -> Result<(String, &str), &'static str> {
    let Some(mut rest) = input.strip_prefix('"') else {
        let end = input.find([',', '\r', '\n', '"']).unwrap_or(input.len());
        let (text, rest) = input.split_at(end);
        if rest.starts_with('"') {
            return Err("unexpected quote in unquoted field");
        }
        return Ok((text.to_owned(), rest));
    };

    let mut text = String::new();
    loop {
        let (part, tail) = rest.split_once('"').ok_or("unterminated quoted field")?;
        text.push_str(part);
        if let Some(escaped) = tail.strip_prefix('"') {
            text.push('"');
            rest = escaped;
        } else if tail.is_empty() || tail.starts_with([',', '\n', '\r']) {
            return Ok((text, tail));
        } else {
            return Err("unexpected character after closing quote");
        }
    }
}
