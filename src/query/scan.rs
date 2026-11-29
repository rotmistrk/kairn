//! Scanner — reading the query text character by character.

use super::error::QueryError;

/// A cursor over the characters of a query.
pub struct Scanner {
    chars: Vec<char>,
    pos: usize,
}

impl Scanner {
    pub fn new(text: &str) -> Self {
        Self {
            chars: text.chars().collect(),
            pos: 0,
        }
    }

    pub fn pos(&self) -> usize {
        self.pos
    }

    pub fn set_pos(&mut self, pos: usize) {
        self.pos = pos;
    }

    pub fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    pub fn peek_at(&self, ahead: usize) -> Option<char> {
        self.chars.get(self.pos + ahead).copied()
    }

    pub fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += 1;
        Some(ch)
    }

    pub fn skip_ws(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.pos += 1;
        }
    }

    pub fn at_end(&mut self) -> bool {
        self.skip_ws();
        self.pos >= self.chars.len()
    }

    /// The text between two positions.
    pub fn slice(&self, from: usize, to: usize) -> String {
        self.chars[from.min(self.chars.len())..to.min(self.chars.len())]
            .iter()
            .collect()
    }

    pub fn error(&self, message: impl Into<String>) -> QueryError {
        QueryError::new(self.pos, message)
    }

    /// Skip spaces, then take `ch` if it is next.
    pub fn eat(&mut self, ch: char) -> bool {
        self.skip_ws();
        if self.peek() == Some(ch) {
            self.pos += 1;
            return true;
        }
        false
    }

    /// Skip spaces, then take `text` if it is next.
    pub fn eat_str(&mut self, text: &str) -> bool {
        self.skip_ws();
        let n = text.chars().count();
        if self.slice(self.pos, self.pos + n) == text {
            self.pos += n;
            return true;
        }
        false
    }

    /// An identifier (letters, digits, `_`; not starting with a digit).
    pub fn word(&mut self) -> Option<String> {
        self.skip_ws();
        let start = self.pos;
        if !self.peek().is_some_and(|c| c.is_alphabetic() || c == '_') {
            return None;
        }
        while self.peek().is_some_and(|c| c.is_alphanumeric() || c == '_') {
            self.pos += 1;
        }
        Some(self.slice(start, self.pos))
    }

    /// Take the keyword `kw` (any case) if it is next as a whole word.
    pub fn eat_keyword(&mut self, kw: &str) -> bool {
        let save = self.pos;
        match self.word() {
            Some(w) if w.eq_ignore_ascii_case(kw) => true,
            _ => {
                self.pos = save;
                false
            }
        }
    }

    /// A number: digits, an optional fraction and exponent.
    pub fn number(&mut self) -> Option<f64> {
        self.skip_ws();
        let start = self.pos;
        self.digits();
        if self.peek() == Some('.') && self.peek_at(1).is_some_and(|c| c.is_ascii_digit()) {
            self.pos += 1;
            self.digits();
        }
        if self.pos == start {
            return None;
        }
        self.exponent();
        self.slice(start, self.pos).parse().ok()
    }

    fn digits(&mut self) {
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.pos += 1;
        }
    }

    fn exponent(&mut self) {
        let sign = usize::from(matches!(self.peek_at(1), Some('+' | '-')));
        let digit = self.peek_at(1 + sign).is_some_and(|c| c.is_ascii_digit());
        if matches!(self.peek(), Some('e' | 'E')) && digit {
            self.pos += 1 + sign;
            self.digits();
        }
    }

    /// A `"..."` string; the opening quote is the next character.
    pub fn string(&mut self) -> Result<String, QueryError> {
        self.pos += 1;
        let mut out = String::new();
        loop {
            match self.bump() {
                None => return Err(self.error("Unterminated string")),
                Some('"') => return Ok(out),
                Some('\\') => out.push(self.string_escape()?),
                Some(c) => out.push(c),
            }
        }
    }

    fn string_escape(&mut self) -> Result<char, QueryError> {
        match self.bump() {
            Some('"') => Ok('"'),
            Some('\\') => Ok('\\'),
            Some('n') => Ok('\n'),
            Some('t') => Ok('\t'),
            _ => Err(QueryError::new(
                self.pos - 1,
                "Unknown escape in string (use \\\" \\\\ \\n \\t)",
            )),
        }
    }

    /// Text up to the next unescaped `delim` (which is consumed). `\<delim>`
    /// gives the delimiter without its backslash; other escapes stay.
    pub fn until(&mut self, delim: char) -> Result<String, QueryError> {
        let mut out = String::new();
        loop {
            match self.bump() {
                None => return Err(self.error(format!("Missing closing {delim}"))),
                Some(c) if c == delim => return Ok(out),
                Some('\\') => match self.bump() {
                    Some(c) if c == delim => out.push(c),
                    Some(c) => {
                        out.push('\\');
                        out.push(c);
                    }
                    None => return Err(self.error(format!("Missing closing {delim}"))),
                },
                Some(c) => out.push(c),
            }
        }
    }
}
