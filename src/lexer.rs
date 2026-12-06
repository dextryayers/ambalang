use crate::ast::Span;
use crate::error::{Diag, Result};

#[derive(Clone, Debug, PartialEq)]
pub enum TokKind {
    Ident(String),
    Int(i64),
    Float(f64),
    Text(String),
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Colon,
    ColonAssign,
    Semicolon,
    Dot,
    DotDot,
    DotDotEq,
    Ellipsis,
    Assign,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    StarStar,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,
    EqEq,
    NotEq,
    Lt,
    Le,
    Gt,
    Ge,
    AndAnd,
    OrOr,
    Bang,
    Amp,
    Pipe,
    PipeGt,
    Caret,
    Tilde,
    Shl,
    Shr,
    Eof,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub kind: TokKind,
    pub span: Span,
}

impl Token {
    pub fn is_word(&self, word: &str) -> bool {
        matches!(&self.kind, TokKind::Ident(s) if s == word)
    }

    pub fn word(&self) -> Option<&str> {
        match &self.kind {
            TokKind::Ident(s) => Some(s),
            _ => None,
        }
    }
}

enum StringSegment {
    Literal(String),
    Expression { span: Span, tokens: Vec<Token> },
}

/// Ngimbangi span saka lexer sekunder (wiwitan baris 1, kolom 1) menyang
/// posisi asli ing sumber utama.
fn shift_span(span: &mut Span, origin: Span) {
    if span.line == 1 {
        span.col += origin.col - 1;
    }
    span.line += origin.line - 1;
}

pub struct Lexer {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Lexer {
            chars: source.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    pub fn tokenize(mut self) -> Result<Vec<Token>> {
        let mut out = Vec::new();
        loop {
            self.skip_space_and_comments()?;
            let span = Span::new(self.line, self.col);
            let Some(c) = self.peek() else {
                out.push(Token {
                    kind: TokKind::Eof,
                    span,
                });
                break;
            };
            let kind = if is_ident_start(c) {
                self.read_ident()
            } else if c.is_ascii_digit() {
                self.read_number(span)?
            } else if c == '"' || c == '\'' {
                self.read_string(span, &mut out)?;
                continue;
            } else {
                self.read_symbol(span)?
            };
            out.push(Token { kind, span });
        }
        Ok(out)
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.chars.get(self.pos).copied()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }

    fn skip_space_and_comments(&mut self) -> Result<()> {
        loop {
            while matches!(self.peek(), Some(c) if c.is_whitespace()) {
                self.bump();
            }
            match (self.peek(), self.peek_at(1)) {
                (Some('/'), Some('/')) => {
                    while let Some(c) = self.peek() {
                        if c == '\n' {
                            break;
                        }
                        self.bump();
                    }
                }
                (Some('#'), _) => {
                    while let Some(c) = self.peek() {
                        if c == '\n' {
                            break;
                        }
                        self.bump();
                    }
                }
                (Some('/'), Some('*')) => {
                    let start = Span::new(self.line, self.col);
                    self.bump();
                    self.bump();
                    let mut closed = false;
                    while let Some(c) = self.peek() {
                        if c == '*' && self.peek_at(1) == Some('/') {
                            self.bump();
                            self.bump();
                            closed = true;
                            break;
                        }
                        self.bump();
                    }
                    if !closed {
                        return Err(Diag::at(start, "komentar blok ora ditutup"));
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    fn read_ident(&mut self) -> TokKind {
        let mut s = String::new();
        while matches!(self.peek(), Some(c) if is_ident_continue(c)) {
            s.push(self.bump().unwrap());
        }
        TokKind::Ident(s)
    }

    fn read_number(&mut self, span: Span) -> Result<TokKind> {
        let mut raw = String::new();
        let mut is_float = false;

        if self.peek() == Some('0') && matches!(self.peek_at(1), Some('x' | 'X')) {
            raw.push(self.bump().unwrap());
            raw.push(self.bump().unwrap());
            let mut digits = 0;
            while matches!(self.peek(), Some(c) if c.is_ascii_hexdigit() || c == '_') {
                let c = self.bump().unwrap();
                if c != '_' {
                    raw.push(c);
                    digits += 1;
                }
            }
            if digits == 0 {
                return Err(Diag::at(span, "angka heksadesimal kosong"));
            }
            let n = i64::from_str_radix(&raw[2..], 16)
                .map_err(|_| Diag::at(span, "angka heksadesimal kegedhen"))?;
            return Ok(TokKind::Int(n));
        }

        if self.peek() == Some('0') && matches!(self.peek_at(1), Some('b' | 'B')) {
            raw.push(self.bump().unwrap());
            raw.push(self.bump().unwrap());
            let mut digits = 0;
            while matches!(self.peek(), Some(c) if c == '0' || c == '1' || c == '_') {
                let c = self.bump().unwrap();
                if c != '_' {
                    raw.push(c);
                    digits += 1;
                }
            }
            if digits == 0 {
                return Err(Diag::at(span, "angka biner kosong"));
            }
            let n = i64::from_str_radix(&raw[2..], 2)
                .map_err(|_| Diag::at(span, "angka biner kegedhen"))?;
            return Ok(TokKind::Int(n));
        }

        while matches!(self.peek(), Some(c) if c.is_ascii_digit() || c == '_') {
            let c = self.bump().unwrap();
            if c != '_' {
                raw.push(c);
            }
        }

        if self.peek() == Some('.') && matches!(self.peek_at(1), Some(c) if c.is_ascii_digit()) {
            is_float = true;
            raw.push(self.bump().unwrap());
            while matches!(self.peek(), Some(c) if c.is_ascii_digit() || c == '_') {
                let c = self.bump().unwrap();
                if c != '_' {
                    raw.push(c);
                }
            }
        }

        if matches!(self.peek(), Some('e' | 'E')) {
            is_float = true;
            raw.push(self.bump().unwrap());
            if matches!(self.peek(), Some('+' | '-')) {
                raw.push(self.bump().unwrap());
            }
            let mut digits = 0;
            while matches!(self.peek(), Some(c) if c.is_ascii_digit() || c == '_') {
                let c = self.bump().unwrap();
                if c != '_' {
                    raw.push(c);
                    digits += 1;
                }
            }
            if digits == 0 {
                return Err(Diag::at(span, "eksponen angka kosong"));
            }
        }

        if is_float {
            let f = raw
                .parse::<f64>()
                .map_err(|_| Diag::at(span, "angka desimal ora valid"))?;
            Ok(TokKind::Float(f))
        } else {
            let n = raw
                .parse::<i64>()
                .map_err(|_| Diag::at(span, "angka kegedhen"))?;
            Ok(TokKind::Int(n))
        }
    }

    fn read_string(&mut self, span: Span, out: &mut Vec<Token>) -> Result<()> {
        let quote = self.bump().unwrap();
        let mut literal = String::new();
        let mut segments: Vec<StringSegment> = Vec::new();
        loop {
            let Some(c) = self.peek() else {
                return Err(Diag::at(span, "teks ora ditutup"));
            };
            if c == quote {
                self.bump();
                break;
            }
            if c == '\\' {
                self.read_escape(span, &mut literal)?;
                continue;
            }
            if c == '$' && self.peek_at(1) == Some('{') {
                self.bump();
                self.bump();
                let expr_span = Span::new(self.line, self.col);
                let source = self.read_interpolation(span)?;
                let mut tokens = Lexer::new(&source).tokenize().map_err(|mut diag| {
                    if let Some(inner) = diag.span.as_mut() {
                        shift_span(inner, expr_span);
                    }
                    diag
                })?;
                tokens.retain(|t| !matches!(t.kind, TokKind::Eof));
                if tokens.is_empty() {
                    return Err(Diag::at(expr_span, "interpolasi kosong"));
                }
                if !literal.is_empty() {
                    segments.push(StringSegment::Literal(std::mem::take(&mut literal)));
                }
                segments.push(StringSegment::Expression {
                    span: expr_span,
                    tokens,
                });
                continue;
            }
            literal.push(self.bump().unwrap());
        }
        if !literal.is_empty() {
            segments.push(StringSegment::Literal(literal));
        }

        if !segments
            .iter()
            .any(|s| matches!(s, StringSegment::Expression { .. }))
        {
            let mut text = String::new();
            for segment in segments {
                if let StringSegment::Literal(part) = segment {
                    text.push_str(&part);
                }
            }
            out.push(Token {
                kind: TokKind::Text(text),
                span,
            });
            return Ok(());
        }

        let mut first = true;
        if matches!(segments.first(), Some(StringSegment::Expression { .. })) {
            out.push(Token {
                kind: TokKind::Text(String::new()),
                span,
            });
            first = false;
        }
        for segment in segments {
            if !first {
                out.push(Token {
                    kind: TokKind::Plus,
                    span,
                });
            }
            first = false;
            match segment {
                StringSegment::Literal(text) => out.push(Token {
                    kind: TokKind::Text(text),
                    span,
                }),
                StringSegment::Expression {
                    span: expr_span,
                    tokens,
                } => {
                    out.push(Token {
                        kind: TokKind::LParen,
                        span: expr_span,
                    });
                    for mut token in tokens {
                        shift_span(&mut token.span, expr_span);
                        out.push(token);
                    }
                    out.push(Token {
                        kind: TokKind::RParen,
                        span: expr_span,
                    });
                }
            }
        }
        Ok(())
    }

    fn read_escape(&mut self, span: Span, out: &mut String) -> Result<()> {
        self.bump();
        let Some(esc) = self.bump() else {
            return Err(Diag::at(span, "escape ora rampung"));
        };
        match esc {
            'n' => out.push('\n'),
            'r' => out.push('\r'),
            't' => out.push('\t'),
            'b' => out.push('\u{0008}'),
            'f' => out.push('\u{000c}'),
            '0' => out.push('\0'),
            '\\' => out.push('\\'),
            '\'' => out.push('\''),
            '"' => out.push('"'),
            '$' => out.push('$'),
            'x' => {
                let mut hex = String::new();
                for _ in 0..2 {
                    match self.peek() {
                        Some(ch) if ch.is_ascii_hexdigit() => {
                            hex.push(ch);
                            self.bump();
                        }
                        _ => {
                            return Err(Diag::at(span, "escape \\x butuh 2 digit hex"));
                        }
                    }
                }
                let v = u32::from_str_radix(&hex, 16).unwrap();
                out.push(char::from_u32(v).unwrap_or('\u{fffd}'));
            }
            'u' => {
                if self.peek() != Some('{') {
                    return Err(Diag::at(span, "escape \\u butuh format \\u{...}"));
                }
                self.bump();
                let mut hex = String::new();
                while let Some(ch) = self.peek() {
                    if ch == '}' {
                        break;
                    }
                    if !ch.is_ascii_hexdigit() || hex.len() >= 6 {
                        return Err(Diag::at(span, "escape \\u ora valid"));
                    }
                    hex.push(ch);
                    self.bump();
                }
                if self.peek() != Some('}') || hex.is_empty() {
                    return Err(Diag::at(span, "escape \\u ora rampung"));
                }
                self.bump();
                let v = u32::from_str_radix(&hex, 16).unwrap();
                let Some(ch) = char::from_u32(v) else {
                    return Err(Diag::at(span, "kode unicode ora valid"));
                };
                out.push(ch);
            }
            other => {
                return Err(Diag::at(span, format!("escape \\{} ora dingerteni", other)));
            }
        }
        Ok(())
    }

    /// Maca isi `${...}` nganti kurung tutup sing cocog. Kurung bersarang
    /// dietung lan kurung ing jero teks ora dianggep.
    fn read_interpolation(&mut self, span: Span) -> Result<String> {
        let mut source = String::new();
        let mut depth = 1usize;
        let mut quote: Option<char> = None;
        let mut escaped = false;
        loop {
            let Some(c) = self.peek() else {
                return Err(Diag::at(span, "interpolasi ora ditutup"));
            };
            if let Some(q) = quote {
                self.bump();
                source.push(c);
                if escaped {
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == q {
                    quote = None;
                }
                continue;
            }
            match c {
                '"' | '\'' => {
                    quote = Some(c);
                    self.bump();
                    source.push(c);
                }
                '{' => {
                    depth += 1;
                    self.bump();
                    source.push(c);
                }
                '}' => {
                    if depth == 1 {
                        self.bump();
                        return Ok(source);
                    }
                    depth -= 1;
                    self.bump();
                    source.push(c);
                }
                _ => {
                    self.bump();
                    source.push(c);
                }
            }
        }
    }

    fn read_symbol(&mut self, span: Span) -> Result<TokKind> {
        let c = self.bump().unwrap();
        let kind = match c {
            '(' => TokKind::LParen,
            ')' => TokKind::RParen,
            '{' => TokKind::LBrace,
            '}' => TokKind::RBrace,
            '[' => TokKind::LBracket,
            ']' => TokKind::RBracket,
            ',' => TokKind::Comma,
            ':' => {
                if self.peek() == Some('=') {
                    self.bump();
                    TokKind::ColonAssign
                } else {
                    TokKind::Colon
                }
            }
            ';' => TokKind::Semicolon,
            '.' => {
                if self.peek() == Some('.') {
                    self.bump();
                    if self.peek() == Some('.') {
                        self.bump();
                        TokKind::Ellipsis
                    } else if self.peek() == Some('=') {
                        self.bump();
                        TokKind::DotDotEq
                    } else {
                        TokKind::DotDot
                    }
                } else {
                    TokKind::Dot
                }
            }
            '+' => {
                if self.peek() == Some('=') {
                    self.bump();
                    TokKind::PlusEq
                } else {
                    TokKind::Plus
                }
            }
            '-' => {
                if self.peek() == Some('=') {
                    self.bump();
                    TokKind::MinusEq
                } else {
                    TokKind::Minus
                }
            }
            '*' => {
                if self.peek() == Some('*') {
                    self.bump();
                    TokKind::StarStar
                } else if self.peek() == Some('=') {
                    self.bump();
                    TokKind::StarEq
                } else {
                    TokKind::Star
                }
            }
            '/' => {
                if self.peek() == Some('=') {
                    self.bump();
                    TokKind::SlashEq
                } else {
                    TokKind::Slash
                }
            }
            '%' => {
                if self.peek() == Some('=') {
                    self.bump();
                    TokKind::PercentEq
                } else {
                    TokKind::Percent
                }
            }
            '=' => {
                if self.peek() == Some('=') {
                    self.bump();
                    TokKind::EqEq
                } else {
                    TokKind::Assign
                }
            }
            '!' => {
                if self.peek() == Some('=') {
                    self.bump();
                    TokKind::NotEq
                } else {
                    TokKind::Bang
                }
            }
            '<' => {
                if self.peek() == Some('=') {
                    self.bump();
                    TokKind::Le
                } else if self.peek() == Some('<') {
                    self.bump();
                    TokKind::Shl
                } else {
                    TokKind::Lt
                }
            }
            '>' => {
                if self.peek() == Some('=') {
                    self.bump();
                    TokKind::Ge
                } else if self.peek() == Some('>') {
                    self.bump();
                    TokKind::Shr
                } else {
                    TokKind::Gt
                }
            }
            '&' => {
                if self.peek() == Some('&') {
                    self.bump();
                    TokKind::AndAnd
                } else {
                    TokKind::Amp
                }
            }
            '|' => {
                if self.peek() == Some('|') {
                    self.bump();
                    TokKind::OrOr
                } else if self.peek() == Some('>') {
                    self.bump();
                    TokKind::PipeGt
                } else {
                    TokKind::Pipe
                }
            }
            '^' => TokKind::Caret,
            '~' => TokKind::Tilde,
            other => {
                return Err(Diag::at(span, format!("karakter '{}' ora dingerteni", other)));
            }
        };
        Ok(kind)
    }
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_ident_continue(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str) -> Vec<TokKind> {
        Lexer::new(source)
            .tokenize()
            .expect("tokenize")
            .into_iter()
            .map(|t| t.kind)
            .collect()
    }

    #[test]
    fn hyphen_is_always_subtraction() {
        assert_eq!(
            kinds("lek-ora"),
            vec![
                TokKind::Ident("lek".to_string()),
                TokKind::Minus,
                TokKind::Ident("ora".to_string()),
                TokKind::Eof,
            ]
        );
    }

    #[test]
    fn ellipsis_is_distinct_from_range() {
        assert_eq!(
            kinds("... .. ..="),
            vec![
                TokKind::Ellipsis,
                TokKind::DotDot,
                TokKind::DotDotEq,
                TokKind::Eof,
            ]
        );
    }

    #[test]
    fn conditional_words_are_single_identifiers() {
        assert_eq!(
            kinds("lekora nekora"),
            vec![
                TokKind::Ident("lekora".to_string()),
                TokKind::Ident("nekora".to_string()),
                TokKind::Eof,
            ]
        );
    }
}
