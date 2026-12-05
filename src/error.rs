use crate::ast::Span;
use std::fmt;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Diag {
    pub path: Option<PathBuf>,
    pub span: Option<Span>,
    pub message: String,
}

impl Diag {
    pub fn new(message: impl Into<String>) -> Self {
        Diag {
            path: None,
            span: None,
            message: message.into(),
        }
    }

    pub fn at(span: Span, message: impl Into<String>) -> Self {
        Diag {
            path: None,
            span: Some(span),
            message: message.into(),
        }
    }

    pub fn with_path(mut self, path: &Path) -> Self {
        if self.path.is_none() {
            self.path = Some(path.to_path_buf());
        }
        self
    }

    pub fn with_span(mut self, span: Span) -> Self {
        if self.span.is_none() {
            self.span = Some(span);
        }
        self
    }

    /// Render the diagnostic with a source line and a caret when the source
    /// file is still available.
    pub fn render(&self) -> String {
        let mut out = self.to_string();
        if let (Some(path), Some(span)) = (&self.path, self.span) {
            let source = std::fs::read_to_string(path)
                .ok()
                .or_else(|| crate::pustaka::source_for(path).map(str::to_string));
            if let Some(source) = source {
                if let Some(line) = source.lines().nth(span.line.saturating_sub(1)) {
                    let number = span.line.to_string();
                    out.push('\n');
                    out.push_str(&format!(" {} | {}\n", number, line));
                    out.push_str(&format!(
                        " {} | {}^\n",
                        " ".repeat(number.len()),
                        " ".repeat(span.col.saturating_sub(1))
                    ));
                }
            }
        }
        out
    }
}

impl fmt::Display for Diag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (&self.path, self.span) {
            (Some(p), Some(s)) => write!(f, "{}:{}:{}: {}", p.display(), s.line, s.col, self.message),
            (Some(p), None) => write!(f, "{}: {}", p.display(), self.message),
            (None, Some(s)) => write!(f, "{}:{}: {}", s.line, s.col, self.message),
            (None, None) => write!(f, "{}", self.message),
        }
    }
}

impl std::error::Error for Diag {}

pub type Result<T> = std::result::Result<T, Diag>;
