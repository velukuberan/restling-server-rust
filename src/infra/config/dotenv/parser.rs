//! Parser for the python-dotenv `.env` grammar.

use super::Entry;

/// Parses `.env` content into raw (unexpanded) entries.
pub(super) fn parse(content: &str) -> Vec<Entry> {
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    // Python reads the file with universal newlines.
    let content = content.replace("\r\n", "\n").replace('\r', "\n");
    let mut reader = Reader::new(&content);
    let mut entries = Vec::new();

    while reader.has_next() {
        match reader.statement() {
            Ok(Some(entry)) => entries.push(entry),
            Ok(None) => {}
            Err(Invalid) => reader.skip_rest_of_line(),
        }
    }
    entries
}

/// A statement that does not follow the grammar.
struct Invalid;

/// Python's `\s` without line breaks.
fn is_inline_space(character: char) -> bool {
    character != '\n' && is_space(character)
}

/// Python's `\s` for `str` patterns.
fn is_space(character: char) -> bool {
    character.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&character)
}

/// Cursor over the normalized file content.
struct Reader {
    chars: Vec<char>,
    position: usize,
}

impl Reader {
    fn new(content: &str) -> Self {
        Self {
            chars: content.chars().collect(),
            position: 0,
        }
    }

    fn has_next(&self) -> bool {
        self.position < self.chars.len()
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.position).copied()
    }

    fn skip_while(&mut self, predicate: impl Fn(char) -> bool) -> usize {
        let start = self.position;
        while self.peek().is_some_and(&predicate) {
            self.position += 1;
        }
        self.position - start
    }

    /// Parses one statement. Returns `None` for blank input or a comment.
    fn statement(&mut self) -> Result<Option<Entry>, Invalid> {
        self.skip_while(is_space);
        if !self.has_next() {
            return Ok(None);
        }
        self.skip_export();
        let key = self.key()?;
        self.skip_while(is_inline_space);

        let value = if self.peek() == Some('=') {
            self.position += 1;
            let spaces = self.skip_while(is_inline_space);
            if spaces > 0 && self.peek() == Some('#') {
                Some(String::new())
            } else {
                Some(self.value()?)
            }
        } else {
            None
        };

        self.skip_comment();
        self.end_of_line()?;
        Ok(key.map(|key| (key, value)))
    }

    /// Skips `export` followed by inline whitespace, if present.
    fn skip_export(&mut self) {
        let keyword: Vec<char> = "export".chars().collect();
        let end = self.position + keyword.len();
        if self.chars.get(self.position..end) == Some(keyword.as_slice())
            && self.chars.get(end).copied().is_some_and(is_inline_space)
        {
            self.position = end;
            self.skip_while(is_inline_space);
        }
    }

    /// Reads a key. Returns `None` at the start of a comment.
    fn key(&mut self) -> Result<Option<String>, Invalid> {
        match self.peek() {
            Some('#') => Ok(None),
            Some('\'') => {
                let start = self.position + 1;
                let length = self.chars[start..]
                    .iter()
                    .position(|&character| character == '\'')
                    .ok_or(Invalid)?;
                if length == 0 {
                    return Err(Invalid);
                }
                self.position = start + length + 1;
                Ok(Some(self.chars[start..start + length].iter().collect()))
            }
            _ => {
                let start = self.position;
                let length = self.skip_while(|character| {
                    character != '=' && character != '#' && !is_space(character)
                });
                if length == 0 {
                    return Err(Invalid);
                }
                Ok(Some(self.chars[start..self.position].iter().collect()))
            }
        }
    }

    fn value(&mut self) -> Result<String, Invalid> {
        match self.peek() {
            Some('\'') => {
                let raw = self.quoted('\'')?;
                Ok(unescape(&raw, &['\\', '\'']))
            }
            Some('"') => {
                let raw = self.quoted('"')?;
                Ok(unescape(
                    &raw,
                    &['\\', '\'', '"', 'a', 'b', 'f', 'n', 'r', 't', 'v'],
                ))
            }
            None | Some('\n') => Ok(String::new()),
            Some(_) => Ok(self.unquoted()),
        }
    }

    /// Reads a quoted value. A backslash always escapes the next character,
    /// including a line break or the quote character.
    fn quoted(&mut self, quote: char) -> Result<String, Invalid> {
        let mut index = self.position + 1;
        loop {
            match self.chars.get(index) {
                None => return Err(Invalid),
                Some('\\') if index + 1 < self.chars.len() => index += 2,
                Some('\\') => return Err(Invalid),
                Some(&character) if character == quote => {
                    let raw = self.chars[self.position + 1..index].iter().collect();
                    self.position = index + 1;
                    return Ok(raw);
                }
                Some(_) => index += 1,
            }
        }
    }

    /// Reads the rest of the line, removes an inline comment introduced by
    /// whitespace and `#`, and trims trailing whitespace.
    fn unquoted(&mut self) -> String {
        let start = self.position;
        self.skip_while(|character| character != '\n');
        let line = &self.chars[start..self.position];

        let mut end = line.len();
        let mut index = 0;
        while index < line.len() {
            if is_space(line[index]) {
                let mut after = index;
                while after < line.len() && is_space(line[after]) {
                    after += 1;
                }
                if line.get(after) == Some(&'#') {
                    end = index;
                    break;
                }
                index = after;
            } else {
                index += 1;
            }
        }

        let value: String = line[..end].iter().collect();
        value.trim_end_matches(is_space).to_owned()
    }

    /// Skips an optional comment: inline whitespace, `#`, rest of the line.
    fn skip_comment(&mut self) {
        let start = self.position;
        self.skip_while(is_inline_space);
        if self.peek() == Some('#') {
            self.skip_while(|character| character != '\n');
        } else {
            self.position = start;
        }
    }

    /// Requires optional inline whitespace followed by a line break or the end.
    fn end_of_line(&mut self) -> Result<(), Invalid> {
        let start = self.position;
        self.skip_while(is_inline_space);
        match self.peek() {
            None => Ok(()),
            Some('\n') => {
                self.position += 1;
                Ok(())
            }
            Some(_) => {
                self.position = start;
                Err(Invalid)
            }
        }
    }

    /// Recovers from an invalid statement: skips to the next line.
    fn skip_rest_of_line(&mut self) {
        self.skip_while(|character| character != '\n');
        if self.peek() == Some('\n') {
            self.position += 1;
        }
    }
}

/// Decodes backslash escapes whose escaped character is in `escapable`.
/// Other backslashes are kept as they are.
fn unescape(raw: &str, escapable: &[char]) -> String {
    let mut result = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();

    while let Some(character) = chars.next() {
        if character == '\\'
            && let Some(&next) = chars.peek()
            && escapable.contains(&next)
        {
            chars.next();
            result.push(match next {
                'a' => '\u{7}',
                'b' => '\u{8}',
                'f' => '\u{c}',
                'n' => '\n',
                'r' => '\r',
                't' => '\t',
                'v' => '\u{b}',
                other => other,
            });
            continue;
        }
        result.push(character);
    }
    result
}
