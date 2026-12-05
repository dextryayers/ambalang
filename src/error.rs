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
