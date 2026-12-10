//! Formatter sumber Ambalang.
//!
//! Formatter iki konservatif: teks, komentar, jeneng, lan urutan token ora
//! diowahi. Sing dirapikake mung spasi horisontal, indentasi adhedhasar
//! kurung, lan baris kosong. Komentar lan teks multi-baris dibiarkan apa anane
//! supaya isi sing sensitif ora rusak.

const INDENT: &str = "    ";

const SYMBOLS: &[&str] = &[
    "...", "..=", "|>", ":=", "**", "==", "!=", "<=", ">=", "&&", "||", "+=", "-=", "*=",
    "/=", "%=", "<<", ">>", "..", "(", ")", "{", "}", "[", "]", ",", ":", ";", ".", "+", "-",
    "*", "/", "%", "<", ">", "=", "!", "&", "|", "^", "~",
];

const RANGE_SYMBOLS: &[&str] = &["..", "..=", "..."];

const BINARY_SYMBOLS: &[&str] = &[
    "=", ":=", "+", "-", "*", "/", "%", "**", "==", "!=", "<", "<=", ">", ">=", "&&", "||",
    "&", "|", "^", "<<", ">>", "+=", "-=", "*=", "/=", "%=", "|>",
];

const PREFIX_KEYWORDS: &[&str] = &[
    "balek", "nek", "lekora", "nekora", "muter", "nganti", "coli", "ing", "minangka", "as",
    "gas", "ambyar", "mumet", "janji", "enteni", "opo", "nalika", "tangkep", "nganggo",
    "ekspor", "impor", "rodok", "paket", "tipe", "pilihan", "golongan", "warisan", "muwani",
    "saklek", "gawe", "barengan", "cocok",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Word,
    Number,
    Text,
    Comment,
    Symbol,
}

#[derive(Clone)]
struct Token {
    kind: Kind,
    text: String,
}

#[derive(Default)]
struct State {
    block_comment: bool,
    string_quote: Option<char>,
}

/// Format kabeh sumber. Baris pungkasan tansah diakhiri newline yen ana isi.
pub fn format_source(source: &str) -> String {
    let mut out = String::new();
    let mut state = State::default();
    let mut depth: isize = 0;
    let mut pending_blank = 0usize;

    for raw in source.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let raw_mode = state.string_quote.is_some() || state.block_comment;
        let formatted = format_line(line, &mut state, &mut depth);

        if raw_mode {
            out.push_str(&formatted);
            out.push('\n');
            pending_blank = 0;
            continue;
        }
        if formatted.trim().is_empty() {
            pending_blank += 1;
            continue;
        }
        if pending_blank > 0 && !out.is_empty() {
            out.push('\n');
        }
        pending_blank = 0;
        out.push_str(formatted.trim_end());
        out.push('\n');
    }

    out
}

fn format_line(line: &str, state: &mut State, depth: &mut isize) -> String {
    if let Some(quote) = state.string_quote {
        let mut escaped = false;
        for c in line.chars() {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == quote {
                state.string_quote = None;
                break;
            }
        }
        return line.to_string();
    }
    if state.block_comment {
        if line.contains("*/") {
            state.block_comment = false;
        }
        return line.to_string();
    }

    let tokens = tokenize(line, state);
    if tokens.is_empty() {
        return String::new();
    }

    let first = tokens
        .iter()
        .find(|token| token.kind != Kind::Comment)
        .or_else(|| tokens.first())
        .expect("token ora kosong");
    let mut level = (*depth).max(0) as usize;
    if first.kind == Kind::Symbol && matches!(first.text.as_str(), "}" | ")" | "]") {
        level = level.saturating_sub(1);
    }

    let mut out = INDENT.repeat(level);
    out.push_str(&format_tokens(&tokens));

    for token in &tokens {
        if token.kind != Kind::Symbol {
            continue;
        }
        match token.text.as_str() {
            "{" | "(" | "[" => *depth += 1,
            "}" | ")" | "]" => *depth = (*depth - 1).max(0),
            _ => {}
        }
    }
    out
}

fn tokenize(line: &str, state: &mut State) -> Vec<Token> {
    let chars: Vec<char> = line.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0usize;

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        let next = chars.get(i + 1).copied();

        if (c == '/' && next == Some('/')) || c == '#' {
            tokens.push(Token {
                kind: Kind::Comment,
                text: chars[i..].iter().collect::<String>().trim_end().to_string(),
            });
            break;
        }
        if c == '/' && next == Some('*') {
            let start = i;
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            if i + 1 < chars.len() {
                i += 2;
            } else {
                i = chars.len();
                state.block_comment = true;
            }
            tokens.push(Token {
                kind: Kind::Comment,
                text: chars[start..i].iter().collect::<String>().trim_end().to_string(),
            });
            if state.block_comment {
                break;
            }
            continue;
        }
        if c == '"' || c == '\'' {
            let start = i;
            let quote = c;
            i += 1;
            let mut closed = false;
            while i < chars.len() {
                let ch = chars[i];
                i += 1;
                if ch == '\\' {
                    i += 1;
                } else if ch == quote {
                    closed = true;
                    break;
                }
            }
            if !closed {
                state.string_quote = Some(quote);
                i = chars.len();
            }
            tokens.push(Token {
                kind: Kind::Text,
                text: chars[start..i.min(chars.len())].iter().collect(),
            });
            if !closed {
                break;
            }
            continue;
        }
        if is_word_start(c) {
            let start = i;
            i += 1;
            while i < chars.len() && is_word_continue(chars[i]) {
                i += 1;
            }
            tokens.push(Token {
                kind: Kind::Word,
                text: chars[start..i].iter().collect(),
            });
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            i = read_number(&chars, i);
            tokens.push(Token {
                kind: Kind::Number,
                text: chars[start..i].iter().collect(),
            });
            continue;
        }

        let rest: String = chars[i..].iter().collect();
        let symbol = SYMBOLS
            .iter()
            .find(|symbol| rest.starts_with(**symbol))
            .copied()
            .unwrap_or_else(|| &rest[0..rest.chars().next().map(char::len_utf8).unwrap_or(1)]);
        i += symbol.chars().count();
        tokens.push(Token {
            kind: Kind::Symbol,
            text: symbol.to_string(),
        });
    }

    tokens
}

fn read_number(chars: &[char], mut i: usize) -> usize {
    if chars[i] == '0' && matches!(chars.get(i + 1).copied(), Some('x' | 'X')) {
        i += 2;
        while matches!(chars.get(i).copied(), Some(c) if c.is_ascii_hexdigit() || c == '_') {
            i += 1;
        }
        return i;
    }
    if chars[i] == '0' && matches!(chars.get(i + 1).copied(), Some('b' | 'B')) {
        i += 2;
        while matches!(chars.get(i).copied(), Some('0' | '1' | '_')) {
            i += 1;
        }
        return i;
    }

    while matches!(chars.get(i).copied(), Some(c) if c.is_ascii_digit() || c == '_') {
        i += 1;
    }
    if chars.get(i) == Some(&'.')
        && matches!(chars.get(i + 1).copied(), Some(c) if c.is_ascii_digit())
    {
        i += 1;
        while matches!(chars.get(i).copied(), Some(c) if c.is_ascii_digit() || c == '_') {
            i += 1;
        }
    }
    if matches!(chars.get(i).copied(), Some('e' | 'E')) {
        let mut j = i + 1;
        if matches!(chars.get(j).copied(), Some('+' | '-')) {
            j += 1;
        }
        if matches!(chars.get(j).copied(), Some(c) if c.is_ascii_digit()) {
            i = j;
            while matches!(chars.get(i).copied(), Some(c) if c.is_ascii_digit() || c == '_') {
                i += 1;
            }
        }
    }
    i
}

fn is_word_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_word_continue(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn format_tokens(tokens: &[Token]) -> String {
    let mut unary = vec![false; tokens.len()];
    for i in 0..tokens.len() {
        if tokens[i].kind == Kind::Symbol && matches!(tokens[i].text.as_str(), "-" | "+" | "!" | "~")
        {
            unary[i] = i == 0 || is_prefix_context(&tokens[i - 1]);
        }
    }

    let mut out = String::new();
    for i in 0..tokens.len() {
        if i > 0 && needs_space(&tokens[i - 1], &tokens[i], unary[i - 1], unary[i]) {
            out.push(' ');
        }
        out.push_str(&tokens[i].text);
    }
    out
}

fn is_prefix_context(prev: &Token) -> bool {
    match prev.kind {
        Kind::Comment => true,
        Kind::Word => PREFIX_KEYWORDS.contains(&prev.text.as_str()),
        Kind::Symbol => matches!(
            prev.text.as_str(),
            "(" | "[" | "{" | "," | ":" | ";" | "=" | ":=" | "+" | "-" | "*" | "/" | "%"
                | "**" | "==" | "!=" | "<" | "<=" | ">" | ">=" | "&&" | "||" | "!" | "&"
                | "|" | "^" | "~" | "<<" | ">>" | "+=" | "-=" | "*=" | "/=" | "%=" | "|>"
                | ".." | "..=" | "..."
        ),
        _ => false,
    }
}

fn needs_space(prev: &Token, curr: &Token, prev_unary: bool, curr_unary: bool) -> bool {
    if prev.kind == Kind::Comment {
        return true;
    }
    if curr.kind == Kind::Comment {
        return true;
    }
    if curr_unary {
        return !matches!(prev.text.as_str(), "(" | "[" | "{" | ".");
    }
    if prev_unary {
        return false;
    }
    if RANGE_SYMBOLS.contains(&curr.text.as_str()) || RANGE_SYMBOLS.contains(&prev.text.as_str()) {
        return false;
    }
    if matches!(curr.text.as_str(), "," | ";" | ")" | "]" | "." | ":") {
        return false;
    }
    if curr.text == "}" {
        return prev.text != "{";
    }
    if matches!(prev.text.as_str(), "(" | "[" | ".") {
        return false;
    }
    if prev.text == ":" || prev.text == "," || prev.text == ";" {
        return true;
    }
    if prev.text == "{" {
        return curr.text != "}";
    }
    if curr.text == "{" {
        return !matches!(prev.text.as_str(), "(" | "[" | "." | "{");
    }
    if curr.text == "(" || curr.text == "[" {
        return !matches!(prev.kind, Kind::Word | Kind::Number | Kind::Text)
            && !matches!(prev.text.as_str(), ")" | "]" | "}");
    }
    if BINARY_SYMBOLS.contains(&curr.text.as_str()) || BINARY_SYMBOLS.contains(&prev.text.as_str()) {
        return true;
    }
    if matches!(prev.text.as_str(), ")" | "]" | "}") {
        return true;
    }
    matches!(prev.kind, Kind::Word | Kind::Number | Kind::Text | Kind::Symbol)
        && matches!(curr.kind, Kind::Word | Kind::Number | Kind::Text)
}

#[cfg(test)]
mod tests {
    use super::format_source;

    fn check(input: &str, expected: &str) {
        let actual = format_source(input);
        assert_eq!(actual, expected, "\ninput:\n{input}\nactual:\n{actual}");
        assert_eq!(format_source(&actual), actual, "format ora idempoten");
    }

    #[test]
    fn normalizes_spacing_and_indentation() {
        check(
            "golongan K{\numum muwani jeneng:teks=\"x\";\ngawe suara():teks{\nbalek iki.jeneng;\n}\n}\n",
            "golongan K {\n    umum muwani jeneng: teks = \"x\";\n    gawe suara(): teks {\n        balek iki.jeneng;\n    }\n}\n",
        );
    }

    #[test]
    fn keeps_else_chain_aligned() {
        check(
            "nek x{\nomong(1);\n}nekora{\nomong(2);\n}\n",
            "nek x {\n    omong(1);\n} nekora {\n    omong(2);\n}\n",
        );
    }

    #[test]
    fn keeps_ranges_and_variadics_tight() {
        check(
            "coli i ing 0..10 {\nmuwani s = xs[0..i];\n}\ngawe f(...xs: angka) { }\n",
            "coli i ing 0..10 {\n    muwani s = xs[0..i];\n}\ngawe f(...xs: angka) {}\n",
        );
    }

    #[test]
    fn distinguishes_unary_and_binary_minus() {
        check(
            "muwani x=-1;\nmuwani y=x-2;\nbalek -x;\n",
            "muwani x = -1;\nmuwani y = x - 2;\nbalek -x;\n",
        );
    }

    #[test]
    fn preserves_comments_and_strings() {
        check(
            "// ndhuwur\nmuwani x=1; // jejer\n/* blok { } */\nomong(\"kurung { ora ngganti indent\");\nomong(2);\n",
            "// ndhuwur\nmuwani x = 1; // jejer\n/* blok { } */\nomong(\"kurung { ora ngganti indent\");\nomong(2);\n",
        );
    }

    #[test]
    fn indents_multiline_collections() {
        check(
            "muwani xs=[\n1,\n2,\n];\n",
            "muwani xs = [\n    1,\n    2,\n];\n",
        );
    }

    #[test]
    fn preserves_multiline_strings_and_collapses_extra_blank_lines() {
        check(
            "muwani s = \"a\n\nb\";\n\n\n\nmuwani x=1;\n",
            "muwani s = \"a\n\nb\";\n\nmuwani x = 1;\n",
        );
    }

    #[test]
    fn empty_input_stays_empty() {
        assert_eq!(format_source(""), "");
        assert_eq!(format_source("   \n\n"), "");
    }
}
