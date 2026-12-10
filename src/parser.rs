use crate::ast::*;
use crate::error::{Diag, Result};
use crate::lang;
use crate::lexer::{TokKind, Token};

pub fn parse_program(tokens: Vec<Token>) -> Result<ModuleAst> {
    Parser {
        toks: tokens,
        pos: 0,
        depth: 0,
        destr: 0,
        defer_counter: 0,
    }
    .parse_module()
}

/// Watesan rekursi parser supaya input sing kakehan nesting ngasilake
/// diagnostik sing resik, dudu stack overflow.
const MAX_NEST: usize = 512;

struct Parser {
    toks: Vec<Token>,
    pos: usize,
    depth: usize,
    destr: usize,
    defer_counter: usize,
}

impl Parser {
    fn enter(&mut self) -> Result<()> {
        self.depth += 1;
        if self.depth > MAX_NEST {
            self.depth -= 1;
            return Err(self.err_here(format!(
                "kedalaman sintaks ngluwihi wates ({MAX_NEST} tingkat)"
            )));
        }
        Ok(())
    }

    fn leave(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    /// Watesan rantai kiwa-tengen kaya `a.b.c` utawa `1 + 1 + 1`.
    ///
    /// Rantai dibangun kanthi iteratif, nanging konsumen AST (pamriksa tipe,
    /// codegen, `Drop`) rekursif liwat saben simpul. Mula rantai uga kudu
    /// diwatesi kaya nesting liyane.
    fn chain(&mut self, n: &mut usize) -> Result<()> {
        *n += 1;
        if *n > MAX_NEST {
            return Err(self.err_here(format!(
                "kedalaman sintaks ngluwihi wates ({MAX_NEST} tingkat)"
            )));
        }
        Ok(())
    }

    fn peek(&self) -> &Token {
        &self.toks[self.pos]
    }

    fn peek_kind(&self) -> &TokKind {
        &self.toks[self.pos].kind
    }

    fn looks_like_label(&self) -> Option<String> {
        if let TokKind::Ident(name) = self.peek_kind() {
            if !lang::is_keyword(name)
                && matches!(
                    self.toks.get(self.pos + 1).map(|t| &t.kind),
                    Some(TokKind::Colon)
                )
            {
                return Some(name.clone());
            }
        }
        None
    }

    fn at_eof(&self) -> bool {
        matches!(self.peek_kind(), TokKind::Eof)
    }

    fn advance(&mut self) -> Token {
        let t = self.toks[self.pos].clone();
        if !matches!(t.kind, TokKind::Eof) {
            self.pos += 1;
        }
        t
    }

    fn err_here(&self, msg: impl Into<String>) -> Diag {
        Diag::at(self.peek().span, msg)
    }

    fn check(&self, kind: &TokKind) -> bool {
        self.peek_kind() == kind
    }

    fn check_word(&self, word: &str) -> bool {
        self.peek().is_word(word)
    }

    fn eat(&mut self, kind: &TokKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn eat_word(&mut self, word: &str) -> bool {
        if self.check_word(word) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, kind: &TokKind, what: &str) -> Result<Token> {
        if self.check(kind) {
            Ok(self.advance())
        } else {
            Err(self.err_here(format!("butuh {}", what)))
        }
    }

    fn expect_word(&mut self, word: &str) -> Result<Token> {
        if self.check_word(word) {
            Ok(self.advance())
        } else {
            Err(self.err_here(format!("butuh '{}'", word)))
        }
    }

    fn raw_ident(&mut self, what: &str) -> Result<(String, Span)> {
        let t = self.peek().clone();
        if let TokKind::Ident(s) = &t.kind {
            let s = s.clone();
            self.advance();
            Ok((s, t.span))
        } else {
            Err(self.err_here(format!("butuh {}", what)))
        }
    }

    fn decl_name(&mut self, what: &str, allow_anyar: bool) -> Result<(String, Span)> {
        let (name, span) = self.raw_ident(what)?;
        if lang::is_keyword(&name) && !(allow_anyar && name == "anyar") {
            return Err(Diag::at(
                span,
                format!("'{}' iku tembung kunci, ora kena dadi {}", name, what),
            ));
        }
        Ok((name, span))
    }

    fn parse_type_name(&mut self) -> Result<String> {
        let (mut name, _) = self.raw_ident("jeneng tipe")?;
        while self.eat(&TokKind::Dot) {
            let (part, _) = self.raw_ident("jeneng tipe")?;
            name.push('.');
            name.push_str(&part);
        }
        Ok(name)
    }

    fn parse_module(&mut self) -> Result<ModuleAst> {
        let mut items = Vec::new();
        let mut package: Option<PackageDecl> = None;
        while !self.at_eof() {
            if self.eat(&TokKind::Semicolon) {
                continue;
            }
            let exported = self.eat_word("ekspor");
            if self.check_word("paket") {
                if exported {
                    return Err(self.err_here("'paket' ora kena diekspor"));
                }
                let start = self.advance().span;
                let (name, _) = self.raw_ident("jeneng paket")?;
                if lang::is_keyword(&name) {
                    return Err(Diag::at(start, format!("'{}' ora kena dadi jeneng paket", name)));
                }
                if package.is_some() {
                    return Err(Diag::at(start, "paket wis dideklarasikake"));
                }
                package = Some(PackageDecl { name });
                self.eat(&TokKind::Semicolon);
                continue;
            }

            if self.check_word("impor") {
                if exported {
                    return Err(self.err_here("'impor' ora kena diekspor"));
                }
                let item = self.parse_import()?;
                items.push(item);
                continue;
            }

            if self.check_word("barengan") {
                let start = self.advance().span;
                self.expect_word("gawe")?;
                let item = self.parse_function(start, true, exported, Access::Public, false)?;
                items.push(item);
                continue;
            }

            if self.check_word("gawe") {
                let start = self.advance().span;
                if matches!(self.peek_kind(), TokKind::Text(_)) {
                    if exported {
                        return Err(Diag::at(start, "impor ora kena diekspor"));
                    }
                    let item = self.parse_import_after(start)?;
                    items.push(item);
                    continue;
                }
                let item = self.parse_function(start, false, exported, Access::Public, false)?;
                items.push(item);
                continue;
            }

            if self.check_word("golongan") {
                let start = self.advance().span;
                let item = self.parse_class(start, exported)?;
                items.push(item);
                continue;
            }

            if self.check_word("pilihan") {
                let start = self.advance().span;
                let item = self.parse_enum(start, exported)?;
                items.push(item);
                continue;
            }

            if self.check_word("tipe") {
                let start = self.advance().span;
                let item = self.parse_type_alias(start, exported)?;
                items.push(item);
                continue;
            }

            if exported {
                if self.check_word("muwani") || self.check_word("saklek") {
                    let stmt = self.parse_stmt()?;
                    if !matches!(stmt.kind, StmtKind::VarDecl { .. }) {
                        return Err(Diag::at(stmt.span, "deklarasi variabel ora valid"));
                    }
                    items.push(Item {
                        exported: true,
                        kind: ItemKind::Stmt(stmt),
                    });
                    continue;
                }
                return Err(self.err_here("'ekspor' kudu ngarepi deklarasi"));
            }

            let stmt = self.parse_stmt()?;
            for expanded in self.expand_destructure(stmt) {
                items.push(Item {
                    exported: false,
                    kind: ItemKind::Stmt(expanded),
                });
            }
        }

        Ok(ModuleAst {
            path: std::path::PathBuf::new(),
            package,
            items,
        })
    }

    fn parse_import(&mut self) -> Result<Item> {
        let start = self.expect_word("impor")?.span;
        self.parse_import_after(start)
    }

    /// Ngurai path lan alias sawise tembung impor (`impor` utawa `gawe`).
    fn parse_import_after(&mut self, start: Span) -> Result<Item> {
        let path = match self.peek_kind().clone() {
            TokKind::Text(s) => {
                self.advance();
                s
            }
            _ => return Err(self.err_here("butuh path teks")),
        };
        let alias = if self.eat_word("minangka") {
            let (name, _) = self.decl_name("alias impor", false)?;
            Some(name)
        } else {
            None
        };
        self.eat(&TokKind::Semicolon);
        Ok(Item {
            exported: false,
            kind: ItemKind::Import(ImportDecl {
                path,
                alias,
                span: start,
            }),
        })
    }

    fn parse_function(
        &mut self,
        start: Span,
        is_async: bool,
        exported: bool,
        access: Access,
        in_class: bool,
    ) -> Result<Item> {
        let (name, _) = self.decl_name("jeneng fungsi", in_class)?;
        let params = self.parse_params()?;
        let ret_type = if self.eat(&TokKind::Colon) {
            Some(self.parse_type_name()?)
        } else {
            None
        };
        let (body, is_decl) = if self.eat(&TokKind::Semicolon) {
            if in_class {
                return Err(Diag::at(start, "metode kelas butuh badan"));
            }
            (Vec::new(), true)
        } else {
            (self.parse_block()?, false)
        };
        Ok(Item {
            exported,
            kind: ItemKind::Function(Function {
                name,
                params,
                ret_type,
                body,
                is_async,
                access,
                span: start,
                is_decl,
            }),
        })
    }

    fn parse_params(&mut self) -> Result<Vec<Param>> {
        self.expect(&TokKind::LParen, "'('")?;
        let mut params = Vec::new();
        if self.eat(&TokKind::RParen) {
            return Ok(params);
        }
        let mut saw_default = false;
        loop {
            let variadic = self.eat(&TokKind::Ellipsis);
            let (name, span) = self.decl_name("jeneng parameter", false)?;
            let type_ann = if self.eat(&TokKind::Colon) {
                Some(self.parse_type_name()?)
            } else {
                None
            };
            let default = if variadic {
                if self.check(&TokKind::Assign) {
                    return Err(Diag::at(
                        span,
                        "parameter variadic ora kena duwe nilai wiwitan",
                    ));
                }
                None
            } else if self.eat(&TokKind::Assign) {
                saw_default = true;
                Some(self.parse_expr()?)
            } else {
                if saw_default {
                    return Err(Diag::at(
                        span,
                        "parameter tanpa nilai wiwitan ora kena sawise parameter default",
                    ));
                }
                None
            };
            if params.iter().any(|p: &Param| p.name == name) {
                return Err(Diag::at(span, format!("parameter '{}' dobel", name)));
            }
            params.push(Param {
                name,
                type_ann,
                default,
                variadic,
                span,
            });
            if variadic {
                if self.eat(&TokKind::Comma) && !self.eat(&TokKind::RParen) {
                    return Err(self.err_here("parameter variadic kudu dadi pungkasan"));
                }
                if !self.check(&TokKind::RParen) {
                    return Err(self.err_here("parameter variadic kudu dadi pungkasan"));
                }
                self.eat(&TokKind::RParen);
                break;
            }
            if self.eat(&TokKind::Comma) {
                if self.eat(&TokKind::RParen) {
                    break;
                }
                continue;
            }
            self.expect(&TokKind::RParen, "')'")?;
            break;
        }
        Ok(params)
    }

    fn parse_class(&mut self, start: Span, exported: bool) -> Result<Item> {
        let (name, _) = self.decl_name("jeneng golongan", false)?;
        let parent = if self.eat_word("warisan") {
            Some(self.parse_type_name()?)
        } else {
            None
        };
        self.expect(&TokKind::LBrace, "'{'")?;
        let mut fields = Vec::new();
        let mut methods = Vec::new();
        while !self.check(&TokKind::RBrace) {
            if self.eat(&TokKind::Semicolon) {
                continue;
            }
            if self.at_eof() {
                return Err(self.err_here("blok golongan ora ditutup"));
            }
            let access = if self.eat_word("umum") {
                Access::Public
            } else if self.eat_word("pribadi") {
                Access::Private
            } else if self.eat_word("terlindungi") {
                Access::Protected
            } else {
                Access::Public
            };
            if self.check_word("muwani") || self.check_word("saklek") {
                let mutable = self.eat_word("muwani");
                if !mutable {
                    self.expect_word("saklek")?;
                }
                let (fname, fspan) = self.decl_name("jeneng field", false)?;
                let type_ann = if self.eat(&TokKind::Colon) {
                    Some(self.parse_type_name()?)
                } else {
                    None
                };
                let init = if self.eat(&TokKind::Assign) {
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                if !mutable && init.is_none() {
                    return Err(Diag::at(fspan, "field saklek kudu duwe nilai wiwitan"));
                }
                fields.push(ClassField {
                    name: fname,
                    mutable,
                    type_ann,
                    init,
                    access,
                    span: fspan,
                });
                self.eat(&TokKind::Semicolon);
                continue;
            }
            if self.check_word("gawe") {
                let mstart = self.advance().span;
                let item = self.parse_function(mstart, false, false, access, true)?;
                if let ItemKind::Function(f) = item.kind {
                    if methods.iter().any(|m: &Function| m.name == f.name) {
                        return Err(Diag::at(f.span, format!("metode '{}' dobel", f.name)));
                    }
                    methods.push(f);
                }
                continue;
            }
            return Err(self.err_here("butuh field utawa metode ing golongan"));
        }
        self.expect(&TokKind::RBrace, "'}'")?;
        Ok(Item {
            exported,
            kind: ItemKind::Class(Class {
                name,
                parent,
                fields,
                methods,
                span: start,
            }),
        })
    }

    fn parse_enum(&mut self, start: Span, exported: bool) -> Result<Item> {
        let (name, _) = self.decl_name("jeneng pilihan", false)?;
        self.expect(&TokKind::LBrace, "'{'")?;
        let mut variants: Vec<EnumVariant> = Vec::new();
        loop {
            if self.eat(&TokKind::Semicolon) {
                continue;
            }
            if self.check(&TokKind::RBrace) {
                if variants.is_empty() {
                    return Err(self.err_here("pilihan kudu duwe paling ora siji varian"));
                }
                self.advance();
                break;
            }
            if self.at_eof() {
                return Err(self.err_here("blok pilihan ora ditutup"));
            }
            let (vname, vspan) = self.decl_name("jeneng varian", false)?;
            if variants.iter().any(|v| v.name == vname) {
                return Err(Diag::at(vspan, format!("varian '{}' dobel", vname)));
            }
            variants.push(EnumVariant {
                name: vname,
            });
            if self.eat(&TokKind::Comma) {
                continue;
            }
            self.expect(&TokKind::RBrace, "'}'")?;
            break;
        }
        Ok(Item {
            exported,
            kind: ItemKind::Enum(EnumDecl {
                name,
                variants,
                span: start,
            }),
        })
    }

    fn parse_type_alias(&mut self, start: Span, exported: bool) -> Result<Item> {
        let (name, _) = self.decl_name("jeneng tipe", false)?;
        self.expect(&TokKind::Assign, "'='")?;
        let target = self.parse_type_name()?;
        self.eat(&TokKind::Semicolon);
        Ok(Item {
            exported,
            kind: ItemKind::TypeAlias(TypeAlias {
                name,
                target,
                span: start,
            }),
        })
    }

    fn parse_block(&mut self) -> Result<Vec<Stmt>> {
        self.enter()?;
        let result = self.parse_block_inner();
        self.leave();
        result
    }

    fn parse_block_inner(&mut self) -> Result<Vec<Stmt>> {
        self.expect(&TokKind::LBrace, "'{'")?;
        self.parse_block_tail()
    }

    /// Nerusake isi blok nganti `}`. Dipisah supaya `kecirit` bisa ngemas
    /// statement sakwise menyang `coba/akhir` tanpa mbaleni kurung buka.
    fn parse_block_tail(&mut self) -> Result<Vec<Stmt>> {
        let mut stmts = Vec::new();
        loop {
            if self.eat(&TokKind::Semicolon) {
                continue;
            }
            if self.check(&TokKind::RBrace) {
                self.advance();
                break;
            }
            if self.at_eof() {
                return Err(self.err_here("blok ora ditutup"));
            }
            if self.check_word("kecirit") {
                let span = self.advance().span;
                let expr = self.parse_expr()?;
                self.eat(&TokKind::Semicolon);
                self.enter()?;
                let rest = self.parse_block_tail();
                self.leave();
                let rest = rest?;
                stmts.extend(self.defer_stmts(expr, span, rest));
                return Ok(stmts);
            }
            let stmt = self.parse_stmt()?;
            for expanded in self.expand_destructure(stmt) {
                stmts.push(expanded);
            }
        }
        Ok(stmts)
    }

    fn defer_stmts(&mut self, expr: Expr, span: Span, rest: Vec<Stmt>) -> Vec<Stmt> {
        let id = self.defer_counter;
        self.defer_counter += 1;
        let name = format!("__defer_{id}");
        let lambda = Expr {
            kind: ExprKind::Lambda {
                params: Vec::new(),
                ret_type: None,
                body: vec![Stmt {
                    kind: StmtKind::Expr(expr),
                    span,
                }],
            },
            span,
        };
        let declaration = Stmt {
            kind: StmtKind::VarDecl {
                mutable: false,
                name: name.clone(),
                type_ann: None,
                init: Some(lambda),
            },
            span,
        };
        let callee = Expr {
            kind: ExprKind::Ident(name),
            span,
        };
        let call = Expr {
            kind: ExprKind::Call {
                callee: Box::new(callee),
                args: Vec::new(),
                named: Vec::new(),
            },
            span,
        };
        let guarded = Stmt {
            kind: StmtKind::Try {
                body: rest,
                catch: None,
                finally: Some(vec![Stmt {
                    kind: StmtKind::Expr(call),
                    span,
                }]),
            },
            span,
        };
        vec![declaration, guarded]
    }

    fn parse_stmt(&mut self) -> Result<Stmt> {
        let start = self.peek().span;
        if self.eat(&TokKind::Semicolon) {
            return Ok(Stmt {
                kind: StmtKind::Block(Vec::new()),
                span: start,
            });
        }
        if self.check(&TokKind::LBrace) {
            let body = self.parse_block()?;
            return Ok(Stmt {
                kind: StmtKind::Block(body),
                span: start,
            });
        }
        if let Some(label) = self.looks_like_label() {
            self.advance();
            self.expect(&TokKind::Colon, "':'")?;
            let body = self.parse_stmt()?;
            return Ok(Stmt {
                kind: StmtKind::Labeled {
                    label,
                    body: Box::new(body),
                },
                span: start,
            });
        }
        if let Some(word) = self.peek().word().map(|s| s.to_string()) {
            match word.as_str() {
                "muwani" => return self.parse_var_decl(true),
                "saklek" => return self.parse_var_decl(false),
                "nek" => return self.parse_if(),
                "muter" => {
                    self.advance();
                    let cond = self.parse_expr()?;
                    let body = self.parse_block()?;
                    self.eat(&TokKind::Semicolon);
                    return Ok(Stmt {
                        kind: StmtKind::While { cond, body },
                        span: start,
                    });
                }
                "coli" => {
                    self.advance();
                    let (first, _) = self.decl_name("jeneng variabel puteran", false)?;
                    let (key, value) = if self.eat(&TokKind::Comma) {
                        let (second, _) = self.decl_name("jeneng variabel puteran", false)?;
                        (Some(first), second)
                    } else {
                        (None, first)
                    };
                    self.expect_word("ing")?;
                    let iterable = self.parse_expr()?;
                    let body = self.parse_block()?;
                    self.eat(&TokKind::Semicolon);
                    return Ok(Stmt {
                        kind: StmtKind::ForEach {
                            key,
                            value,
                            iterable,
                            body,
                        },
                        span: start,
                    });
                }
                "nganti" => {
                    self.advance();
                    let cond = self.parse_expr()?;
                    let body = self.parse_block()?;
                    self.eat(&TokKind::Semicolon);
                    return Ok(Stmt {
                        kind: StmtKind::DoUntil { cond, body },
                        span: start,
                    });
                }
                "mandek" => {
                    self.advance();
                    let label = if self.eat_word("ing") {
                        Some(self.decl_name("label puteran", false)?.0)
                    } else {
                        None
                    };
                    self.eat(&TokKind::Semicolon);
                    return Ok(Stmt {
                        kind: match label {
                            Some(label) => StmtKind::BreakLabel(label),
                            None => StmtKind::Break,
                        },
                        span: start,
                    });
                }
                "skip" => {
                    self.advance();
                    let label = if self.eat_word("ing") {
                        Some(self.decl_name("label puteran", false)?.0)
                    } else {
                        None
                    };
                    self.eat(&TokKind::Semicolon);
                    return Ok(Stmt {
                        kind: match label {
                            Some(label) => StmtKind::ContinueLabel(label),
                            None => StmtKind::Continue,
                        },
                        span: start,
                    });
                }
                "balek" => {
                    self.advance();
                    let expr = self.parse_optional_stmt_expr(start)?;
                    self.eat(&TokKind::Semicolon);
                    return Ok(Stmt {
                        kind: StmtKind::Return(expr),
                        span: start,
                    });
                }
                "coba" => return self.parse_try(),
                "ambyar" => {
                    self.advance();
                    let expr = self.parse_expr()?;
                    self.eat(&TokKind::Semicolon);
                    return Ok(Stmt {
                        kind: StmtKind::Throw(expr),
                        span: start,
                    });
                }
                "mumet" => {
                    self.advance();
                    let expr = self.parse_expr()?;
                    self.eat(&TokKind::Semicolon);
                    return Ok(Stmt {
                        kind: StmtKind::Fatal(expr),
                        span: start,
                    });
                }
                "nganggo" => {
                    self.advance();
                    let (name, _) = self.raw_ident("jeneng variabel nganggo")?;
                    self.expect(&TokKind::Assign, "'='")?;
                    let init = self.parse_expr()?;
                    let body = self.parse_block()?;
                    self.eat(&TokKind::Semicolon);
                    let decl = Stmt {
                        kind: StmtKind::VarDecl {
                            mutable: false,
                            name: name.clone(),
                            type_ann: None,
                            init: Some(init),
                        },
                        span: start,
                    };
                    let enter = method_call_stmt(&name, "mlebu", start);
                    let exit = method_call_stmt(&name, "metu", start);
                    let try_stmt = Stmt {
                        kind: StmtKind::Try {
                            body,
                            catch: None,
                            finally: Some(vec![exit]),
                        },
                        span: start,
                    };
                    return Ok(Stmt {
                        kind: StmtKind::Block(vec![decl, enter, try_stmt]),
                        span: start,
                    });
                }
                "cocok" => return self.parse_match(),
                "gas" => {
                    self.advance();
                    let expr = self.parse_expr()?;
                    self.eat(&TokKind::Semicolon);
                    return Ok(Stmt {
                        kind: StmtKind::Gas(expr),
                        span: start,
                    });
                }
                "cangkeman" => {
                    self.advance();
                    let body = self.parse_block()?;
                    self.eat(&TokKind::Semicolon);
                    return Ok(Stmt {
                        kind: StmtKind::Cangkeman(body),
                        span: start,
                    });
                }
                "wis" => {
                    self.advance();
                    let expr = self.parse_optional_stmt_expr(start)?;
                    self.eat(&TokKind::Semicolon);
                    return Ok(Stmt {
                        kind: StmtKind::Exit(expr),
                        span: start,
                    });
                }
                "baku" => {
                    self.advance();
                    let body = self.parse_block()?;
                    self.eat(&TokKind::Semicolon);
                    return Ok(Stmt {
                        kind: StmtKind::Baku(body),
                        span: start,
                    });
                }
                "rodok" => {
                    return self.parse_py_import();
                }
                "gawe" | "golongan" | "pilihan" | "tipe" | "impor" | "paket"
                | "ekspor" | "barengan" => {
                    return Err(Diag::at(
                        start,
                        format!("'{}' mung kena ing tingkat paling dhuwur", word),
                    ));
                }
                "tangkep" | "akhir" | "nalika" | "lekora" | "nekora" => {
                    return Err(Diag::at(start, format!("'{}' ora kena ing kene", word)));
                }
                _ => {}
            }
        }
        if matches!(self.peek_kind(), TokKind::Ident(_))
            && matches!(
                self.toks.get(self.pos + 1).map(|t| &t.kind),
                Some(TokKind::ColonAssign)
            )
        {
            let (name, _) = self.decl_name("jeneng variabel", false)?;
            self.expect(&TokKind::ColonAssign, "':='")?;
            let init = self.parse_expr()?;
            self.eat(&TokKind::Semicolon);
            return Ok(Stmt {
                kind: StmtKind::VarDecl {
                    mutable: true,
                    name,
                    type_ann: None,
                    init: Some(init),
                },
                span: start,
            });
        }
        let expr = self.parse_expr()?;
        self.eat(&TokKind::Semicolon);
        Ok(Stmt {
            kind: StmtKind::Expr(expr),
            span: start,
        })
    }

    fn parse_optional_stmt_expr(&mut self, start: Span) -> Result<Option<Expr>> {
        if matches!(
            self.peek_kind(),
            TokKind::Semicolon | TokKind::RBrace | TokKind::Eof
        ) {
            return Ok(None);
        }
        if self.peek().span.line > start.line {
            if self.looks_like_label().is_some() {
                return Ok(None);
            }
            if let Some(w) = self.peek().word() {
                if lang::starts_statement(w) {
                    return Ok(None);
                }
            }
        }
        Ok(Some(self.parse_expr()?))
    }

    fn parse_py_import(&mut self) -> Result<Stmt> {
        let start = self.advance().span;
        let (mut module, _) = self.raw_ident("jeneng modul Python")?;
        while self.eat(&TokKind::Dot) {
            let (part, _) = self.raw_ident("jeneng modul Python")?;
            module.push('.');
            module.push_str(&part);
        }
        let alias = if self.eat_word("minangka") {
            self.decl_name("alias Python", false)?.0
        } else {
            module.rsplit('.').next().unwrap_or(&module).to_string()
        };
        self.eat(&TokKind::Semicolon);
        let call = Expr {
            kind: ExprKind::Call {
                callee: Box::new(Expr {
                    kind: ExprKind::Ident("py_impor".to_string()),
                    span: start,
                }),
                args: vec![Expr {
                    kind: ExprKind::Text(module),
                    span: start,
                }],
                named: Vec::new(),
            },
            span: start,
        };
        Ok(Stmt {
            kind: StmtKind::VarDecl {
                mutable: false,
                name: alias,
                type_ann: None,
                init: Some(call),
            },
            span: start,
        })
    }

    fn parse_var_decl(&mut self, mutable: bool) -> Result<Stmt> {
        let start = self.advance().span;

        if self.check(&TokKind::LBracket) || self.check(&TokKind::LBrace) {
            let is_obj = self.check(&TokKind::LBrace);
            let close = if is_obj {
                TokKind::RBrace
            } else {
                TokKind::RBracket
            };
            self.advance();
            let mut targets = Vec::new();
            if !self.eat(&close) {
                loop {
                    if is_obj {
                        let (key, _) = self.raw_ident("kunci pola")?;
                        let name = if self.eat(&TokKind::Colon) {
                            self.raw_ident("jeneng variabel")?.0
                        } else {
                            key.clone()
                        };
                        targets.push((Some(key), name));
                    } else {
                        let (name, _) = self.raw_ident("jeneng variabel")?;
                        targets.push((None, name));
                    }
                    if self.eat(&TokKind::Comma) {
                        if self.eat(&close) {
                            break;
                        }
                        continue;
                    }
                    self.expect(&close, "panutup pola")?;
                    break;
                }
            }
            self.expect(&TokKind::Assign, "'='")?;
            let init = self.parse_expr()?;
            self.eat(&TokKind::Semicolon);
            return Ok(Stmt {
                kind: StmtKind::Destructure {
                    mutable,
                    init,
                    targets,
                },
                span: start,
            });
        }

        let (name, nspan) = self.decl_name("jeneng variabel", false)?;
        let type_ann = if self.eat(&TokKind::Colon) {
            Some(self.parse_type_name()?)
        } else {
            None
        };
        let init = if self.eat(&TokKind::Assign) {
            Some(self.parse_expr()?)
        } else {
            None
        };
        if !mutable && init.is_none() {
            return Err(Diag::at(nspan, "variabel saklek kudu duwe nilai wiwitan"));
        }
        self.eat(&TokKind::Semicolon);
        Ok(Stmt {
            kind: StmtKind::VarDecl {
                mutable,
                name,
                type_ann,
                init,
            },
            span: start,
        })
    }

    /// Pecah `muwani [a, b] = xs` dadi deklarasi biasa: siji variabel
    /// sauntara kanggo nilai asal, banjur saben target njupuk bageane.
    fn expand_destructure(&mut self, stmt: Stmt) -> Vec<Stmt> {
        let StmtKind::Destructure {
            mutable,
            init,
            targets,
        } = stmt.kind
        else {
            return vec![stmt];
        };
        let span = stmt.span;
        let hidden = format!("__destr_{}_{}_{}", span.line, span.col, self.destr);
        self.destr += 1;

        let mut out = vec![Stmt {
            kind: StmtKind::VarDecl {
                mutable: false,
                name: hidden.clone(),
                type_ann: None,
                init: Some(init),
            },
            span,
        }];

        for (i, (key, name)) in targets.into_iter().enumerate() {
            let value = match key {
                Some(k) => {
                    let callee = Expr {
                        kind: ExprKind::Ident("jupuk".to_string()),
                        span,
                    };
                    let obj = Expr {
                        kind: ExprKind::Ident(hidden.clone()),
                        span,
                    };
                    let key_expr = Expr {
                        kind: ExprKind::Text(k),
                        span,
                    };
                    Expr {
                        kind: ExprKind::Call {
                            callee: Box::new(callee),
                            args: vec![obj, key_expr],
                            named: Vec::new(),
                        },
                        span,
                    }
                }
                None => {
                    let obj = Expr {
                        kind: ExprKind::Ident(hidden.clone()),
                        span,
                    };
                    let idx = Expr {
                        kind: ExprKind::Int(i as i64),
                        span,
                    };
                    Expr {
                        kind: ExprKind::Index {
                            object: Box::new(obj),
                            index: Box::new(idx),
                        },
                        span,
                    }
                }
            };
            out.push(Stmt {
                kind: StmtKind::VarDecl {
                    mutable,
                    name,
                    type_ann: None,
                    init: Some(value),
                },
                span,
            });
        }
        out
    }

    fn parse_if(&mut self) -> Result<Stmt> {
        let start = self.advance().span;
        let cond = self.parse_expr()?;
        let then_branch = self.parse_block()?;
        let mut branches = vec![(cond, then_branch)];
        let mut else_branch: Option<Box<Stmt>> = None;
        loop {
            if self.eat_word("lekora") {
                let cond = self.parse_expr()?;
                let body = self.parse_block()?;
                branches.push((cond, body));
            } else if self.eat_word("nekora") {
                let bstart = self.peek().span;
                let body = self.parse_block()?;
                else_branch = Some(Box::new(Stmt {
                    kind: StmtKind::Block(body),
                    span: bstart,
                }));
                break;
            } else {
                break;
            }
        }
        for (cond, then_branch) in branches.into_iter().rev() {
            let s = Stmt {
                kind: StmtKind::If {
                    cond,
                    then_branch,
                    else_branch: else_branch.take(),
                },
                span: start,
            };
            else_branch = Some(Box::new(s));
        }
        self.eat(&TokKind::Semicolon);
        Ok(*else_branch.expect("cabang nek"))
    }

    fn parse_try(&mut self) -> Result<Stmt> {
        let start = self.advance().span;
        let body = self.parse_block()?;
        let mut catch = None;
        let mut finally = None;
        if self.eat_word("tangkep") {
            let binding = if self.check(&TokKind::LBrace) {
                None
            } else {
                Some(self.decl_name("jeneng kesalahan", false)?.0)
            };
            let cbody = self.parse_block()?;
            catch = Some(Catch {
                binding,
                body: cbody,
            });
        }
        if self.eat_word("akhir") {
            finally = Some(self.parse_block()?);
        }
        if self.check_word("tangkep") {
            return Err(self.err_here("'tangkep' kudu sadurunge 'akhir'"));
        }
        self.eat(&TokKind::Semicolon);
        Ok(Stmt {
            kind: StmtKind::Try {
                body,
                catch,
                finally,
            },
            span: start,
        })
    }

    fn parse_match(&mut self) -> Result<Stmt> {
        let start = self.advance().span;
        let value = self.parse_expr()?;
        self.expect(&TokKind::LBrace, "'{'")?;
        let mut arms = Vec::new();
        let mut default = None;
        loop {
            if self.eat(&TokKind::Semicolon) {
                continue;
            }
            if self.eat(&TokKind::RBrace) {
                break;
            }
            if self.at_eof() {
                return Err(self.err_here("blok cocok ora ditutup"));
            }
            if self.eat_word("nalika") {
                let mut patterns = vec![self.parse_pattern()?];
                while self.eat(&TokKind::Comma) {
                    if self.check(&TokKind::LBrace) {
                        break;
                    }
                    patterns.push(self.parse_pattern()?);
                }
                let guard = if self.eat_word("nek") {
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                let body = self.parse_block()?;
                arms.push(MatchArm {
                    patterns,
                    guard,
                    body,
                });
                continue;
            }
            if self.eat_word("nekora") {
                if default.is_some() {
                    return Err(self.err_here("'nekora' ing cocok mung sepisan"));
                }
                default = Some(self.parse_block()?);
                while self.eat(&TokKind::Semicolon) {}
                self.expect(&TokKind::RBrace, "'}'")?;
                break;
            }
            return Err(self.err_here("butuh 'nalika' utawa 'nekora' ing cocok"));
        }
        self.eat(&TokKind::Semicolon);
        Ok(Stmt {
            kind: StmtKind::Match {
                value,
                arms,
                default,
            },
            span: start,
        })
    }

    fn parse_pattern(&mut self) -> Result<Pattern> {
        self.enter()?;
        let result = self.parse_pattern_inner();
        self.leave();
        result
    }

    fn parse_pattern_inner(&mut self) -> Result<Pattern> {
        let negative = self.eat(&TokKind::Minus);
        let t = self.peek().clone();
        let pat = match &t.kind {
            TokKind::Int(n) => {
                self.advance();
                Pattern::Int(if negative { -n } else { *n })
            }
            TokKind::Float(f) => {
                self.advance();
                Pattern::Float(if negative { -f } else { *f })
            }
            TokKind::Text(s) => {
                if negative {
                    return Err(Diag::at(t.span, "teks ora kena tanda minus"));
                }
                self.advance();
                Pattern::Text(s.clone())
            }
            TokKind::Ident(w) => {
                let w = w.clone();
                self.advance();
                match w.as_str() {
                    "_" => Pattern::Wildcard,
                    "iyo" => Pattern::Bool(true),
                    "ora" => Pattern::Bool(false),
                    "kosong" => Pattern::Null,
                    _ if lang::is_keyword(&w) => {
                        return Err(Diag::at(t.span, format!("pola '{}' ora dingerteni", w)));
                    }
                    _ => {
                        if self.eat(&TokKind::Dot) {
                            let (variant, _) = self.raw_ident("jeneng varian")?;
                            Pattern::Enum {
                                enum_name: w,
                                variant,
                            }
                        } else {
                            Pattern::Bind(w)
                        }
                    }
                }
            }
            TokKind::LBracket => {
                self.advance();
                let mut items = Vec::new();
                if !self.eat(&TokKind::RBracket) {
                    loop {
                        items.push(self.parse_pattern()?);
                        if self.eat(&TokKind::Comma) {
                            if self.eat(&TokKind::RBracket) {
                                break;
                            }
                            continue;
                        }
                        self.expect(&TokKind::RBracket, "']'")?;
                        break;
                    }
                }
                Pattern::Array(items)
            }
            TokKind::LBrace => {
                self.advance();
                let mut entries = Vec::new();
                if !self.eat(&TokKind::RBrace) {
                    loop {
                        let key = match self.peek_kind().clone() {
                            TokKind::Text(s) => {
                                self.advance();
                                s
                            }
                            TokKind::Ident(s) => {
                                self.advance();
                                s
                            }
                            _ => {
                                return Err(self.err_here("kunci pola kudu teks utawa jeneng"));
                            }
                        };
                        let pat = if self.eat(&TokKind::Colon) {
                            self.parse_pattern()?
                        } else {
                            if lang::is_keyword(&key) {
                                return Err(Diag::at(
                                    t.span,
                                    format!("'{}' iku tembung kunci, ora kena dadi ikatan", key),
                                ));
                            }
                            Pattern::Bind(key.clone())
                        };
                        entries.push((key, pat));
                        if self.eat(&TokKind::Comma) {
                            if self.eat(&TokKind::RBrace) {
                                break;
                            }
                            continue;
                        }
                        self.expect(&TokKind::RBrace, "'}'")?;
                        break;
                    }
                }
                Pattern::Object(entries)
            }
            _ => return Err(Diag::at(t.span, "pola ora valid")),
        };
        if negative && !matches!(pat, Pattern::Int(_) | Pattern::Float(_)) {
            return Err(Diag::at(t.span, "tanda minus mung kanggo angka"));
        }
        Ok(pat)
    }

    fn parse_expr(&mut self) -> Result<Expr> {
        self.enter()?;
        let result = self.parse_expr_inner();
        self.leave();
        result
    }

    fn parse_expr_inner(&mut self) -> Result<Expr> {
        self.parse_assign()
    }

    /// Assignment rantai-tengen `a = b = c`; mung rekursi nyata sing diitung.
    fn parse_assign_nested(&mut self) -> Result<Expr> {
        self.enter()?;
        let result = self.parse_assign();
        self.leave();
        result
    }

    fn parse_assign(&mut self) -> Result<Expr> {
        let left = self.parse_pipe()?;
        let op = match self.peek_kind() {
            TokKind::Assign => Some(AssignOp::Assign),
            TokKind::PlusEq => Some(AssignOp::Add),
            TokKind::MinusEq => Some(AssignOp::Sub),
            TokKind::StarEq => Some(AssignOp::Mul),
            TokKind::SlashEq => Some(AssignOp::Div),
            TokKind::PercentEq => Some(AssignOp::Mod),
            _ => None,
        };
        if let Some(op) = op {
            self.advance();
            if !matches!(
                left.kind,
                ExprKind::Ident(_) | ExprKind::Index { .. } | ExprKind::Field { .. }
            ) {
                return Err(Diag::at(left.span, "target assignment ora valid"));
            }
            let value = self.parse_assign_nested()?;
            let span = left.span;
            return Ok(Expr {
                kind: ExprKind::Assign {
                    op,
                    target: Box::new(left),
                    value: Box::new(value),
                },
                span,
            });
        }
        Ok(left)
    }

    fn parse_pipe(&mut self) -> Result<Expr> {
        let mut value = self.parse_range()?;
        let mut chain = 0;
        while self.eat(&TokKind::PipeGt) {
            self.chain(&mut chain)?;
            let target = self.parse_range()?;
            let span = value.span;
            value = match target.kind {
                ExprKind::Call { callee, mut args, named } => {
                    args.insert(0, value);
                    Expr {
                        kind: ExprKind::Call { callee, args, named },
                        span,
                    }
                }
                _ => Expr {
                    kind: ExprKind::Call {
                        callee: Box::new(target),
                        args: vec![value],
                        named: Vec::new(),
                    },
                    span,
                },
            };
        }
        Ok(value)
    }

    fn parse_range(&mut self) -> Result<Expr> {
        let start = self.parse_or()?;
        let inclusive = match self.peek_kind() {
            TokKind::DotDot => false,
            TokKind::DotDotEq => true,
            _ => return Ok(start),
        };
        self.advance();
        let end = self.parse_or()?;
        let span = start.span;
        Ok(Expr {
            kind: ExprKind::Range {
                start: Box::new(start),
                end: Box::new(end),
                inclusive,
            },
            span,
        })
    }

    fn parse_or(&mut self) -> Result<Expr> {
        let mut left = self.parse_and()?;
        let mut chain = 0;
        while self.eat(&TokKind::OrOr) {
            self.chain(&mut chain)?;
            let right = self.parse_and()?;
            let span = left.span;
            left = Expr {
                kind: ExprKind::Logical {
                    op: LogicalOp::Or,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr> {
        let mut left = self.parse_bitor()?;
        let mut chain = 0;
        while self.eat(&TokKind::AndAnd) {
            self.chain(&mut chain)?;
            let right = self.parse_bitor()?;
            let span = left.span;
            left = Expr {
                kind: ExprKind::Logical {
                    op: LogicalOp::And,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_bitor(&mut self) -> Result<Expr> {
        let mut left = self.parse_bitxor()?;
        let mut chain = 0;
        while self.eat(&TokKind::Pipe) {
            self.chain(&mut chain)?;
            let right = self.parse_bitxor()?;
            let span = left.span;
            left = Expr {
                kind: ExprKind::Binary {
                    op: BinOp::BitOr,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_bitxor(&mut self) -> Result<Expr> {
        let mut left = self.parse_bitand()?;
        let mut chain = 0;
        while self.eat(&TokKind::Caret) {
            self.chain(&mut chain)?;
            let right = self.parse_bitand()?;
            let span = left.span;
            left = Expr {
                kind: ExprKind::Binary {
                    op: BinOp::BitXor,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_bitand(&mut self) -> Result<Expr> {
        let mut left = self.parse_equality()?;
        let mut chain = 0;
        while self.eat(&TokKind::Amp) {
            self.chain(&mut chain)?;
            let right = self.parse_equality()?;
            let span = left.span;
            left = Expr {
                kind: ExprKind::Binary {
                    op: BinOp::BitAnd,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_equality(&mut self) -> Result<Expr> {
        let mut left = self.parse_comparison()?;
        let mut chain = 0;
        loop {
            let op = match self.peek_kind() {
                TokKind::EqEq => BinOp::Eq,
                TokKind::NotEq => BinOp::Ne,
                _ => break,
            };
            self.chain(&mut chain)?;
            self.advance();
            let right = self.parse_comparison()?;
            let span = left.span;
            left = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expr> {
        let mut left = self.parse_shift()?;
        let mut chain = 0;
        loop {
            let op = if self.check_word("ing") {
                self.advance();
                BinOp::In
            } else {
                match self.peek_kind() {
                    TokKind::Lt => BinOp::Lt,
                    TokKind::Le => BinOp::Le,
                    TokKind::Gt => BinOp::Gt,
                    TokKind::Ge => BinOp::Ge,
                    _ => break,
                }
            };
            if !matches!(op, BinOp::In) {
                self.advance();
            }
            self.chain(&mut chain)?;
            let right = self.parse_shift()?;
            let span = left.span;
            left = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_shift(&mut self) -> Result<Expr> {
        let mut left = self.parse_add()?;
        let mut chain = 0;
        loop {
            let op = match self.peek_kind() {
                TokKind::Shl => BinOp::Shl,
                TokKind::Shr => BinOp::Shr,
                _ => break,
            };
            self.chain(&mut chain)?;
            self.advance();
            let right = self.parse_add()?;
            let span = left.span;
            left = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_add(&mut self) -> Result<Expr> {
        let mut left = self.parse_mul()?;
        let mut chain = 0;
        loop {
            let op = match self.peek_kind() {
                TokKind::Plus => BinOp::Add,
                TokKind::Minus => BinOp::Sub,
                _ => break,
            };
            self.chain(&mut chain)?;
            self.advance();
            let right = self.parse_mul()?;
            let span = left.span;
            left = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<Expr> {
        let mut left = self.parse_unary()?;
        let mut chain = 0;
        loop {
            let op = match self.peek_kind() {
                TokKind::Star => BinOp::Mul,
                TokKind::Slash => BinOp::Div,
                TokKind::Percent => BinOp::Mod,
                _ => break,
            };
            self.chain(&mut chain)?;
            self.advance();
            let right = self.parse_unary()?;
            let span = left.span;
            left = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    /// Rekursi prefix unary (`!!x`, `pinjam x`, `2 ** x`); mung rekursi nyata
    /// sing ngonsumsi budget kedalaman.
    fn parse_unary_nested(&mut self) -> Result<Expr> {
        self.enter()?;
        let result = self.parse_unary();
        self.leave();
        result
    }

    fn parse_unary(&mut self) -> Result<Expr> {
        let start = self.peek().span;
        if let Some(word) = self.peek().word().map(|s| s.to_string()) {
            if word == "pinjam" {
                self.advance();
                let mutable = self.eat_word("muwani");
                let inner = self.parse_unary_nested()?;
                return Ok(Expr {
                    kind: ExprKind::Borrow {
                        mutable,
                        expr: Box::new(inner),
                    },
                    span: start,
                });
            }
            let prefix = match word.as_str() {
                "alamat" | "referensi" | "opo" | "enteni" | "janji" => Some(word),
                _ => None,
            };
            if let Some(word) = prefix {
                self.advance();
                let inner = self.parse_unary_nested()?;
                let kind = match word.as_str() {
                    "alamat" => ExprKind::Address(Box::new(inner)),
                    "referensi" => ExprKind::Deref(Box::new(inner)),
                    "opo" => ExprKind::TypeOf(Box::new(inner)),
                    "enteni" => ExprKind::Await(Box::new(inner)),
                    "janji" => ExprKind::Promise(Box::new(inner)),
                    _ => unreachable!(),
                };
                return Ok(Expr { kind, span: start });
            }
        }
        let op = match self.peek_kind() {
            TokKind::Minus => Some(UnOp::Neg),
            TokKind::Plus => Some(UnOp::Pos),
            TokKind::Bang => Some(UnOp::Not),
            TokKind::Tilde => Some(UnOp::BitNot),
            _ => None,
        };
        if let Some(op) = op {
            self.advance();
            let inner = self.parse_unary_nested()?;
            return Ok(Expr {
                kind: ExprKind::Unary {
                    op,
                    expr: Box::new(inner),
                },
                span: start,
            });
        }
        let mut expr = self.parse_postfix()?;
        if self.eat(&TokKind::StarStar) {
            let right = self.parse_unary_nested()?;
            let span = expr.span;
            expr = Expr {
                kind: ExprKind::Binary {
                    op: BinOp::Pow,
                    left: Box::new(expr),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(expr)
    }

    fn parse_postfix(&mut self) -> Result<Expr> {
        let mut expr = self.parse_primary()?;
        let mut chain = 0;
        loop {
            if self.eat(&TokKind::LParen) {
                self.chain(&mut chain)?;
                let (args, named) = self.parse_call_args_after_lparen()?;
                let span = expr.span;
                expr = Expr {
                    kind: ExprKind::Call {
                        callee: Box::new(expr),
                        args,
                        named,
                    },
                    span,
                };
                continue;
            }
            if self.eat(&TokKind::LBracket) {
                self.chain(&mut chain)?;
                let span = expr.span;
                let start = if matches!(self.peek_kind(), TokKind::DotDot | TokKind::DotDotEq) {
                    None
                } else {
                    Some(self.parse_or()?)
                };
                let inclusive = match self.peek_kind() {
                    TokKind::DotDot => Some(false),
                    TokKind::DotDotEq => Some(true),
                    _ => None,
                };
                if let Some(inclusive) = inclusive {
                    self.advance();
                    let end = if self.check(&TokKind::RBracket) {
                        None
                    } else {
                        Some(self.parse_or()?)
                    };
                    self.expect(&TokKind::RBracket, "']'")?;
                    expr = Expr {
                        kind: ExprKind::Slice {
                            object: Box::new(expr),
                            start: start.map(Box::new),
                            end: end.map(Box::new),
                            inclusive,
                        },
                        span,
                    };
                } else {
                    self.expect(&TokKind::RBracket, "']'")?;
                    expr = Expr {
                        kind: ExprKind::Index {
                            object: Box::new(expr),
                            index: Box::new(start.expect("indeks")),
                        },
                        span,
                    };
                }
                continue;
            }
            if self.eat(&TokKind::Dot) {
                self.chain(&mut chain)?;
                let (field, _) = self.raw_ident("jeneng field")?;
                let span = expr.span;
                expr = Expr {
                    kind: ExprKind::Field {
                        object: Box::new(expr),
                        field,
                    },
                    span,
                };
                continue;
            }
            if self.check_word("as") || self.check_word("minangka") {
                self.chain(&mut chain)?;
                let checked = self.peek().is_word("minangka");
                self.advance();
                let target = self.parse_type_name()?;
                let span = expr.span;
                expr = Expr {
                    kind: ExprKind::Cast {
                        expr: Box::new(expr),
                        target,
                        checked,
                    },
                    span,
                };
                continue;
            }
            break;
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr> {
        let t = self.peek().clone();
        let span = t.span;
        match &t.kind {
            TokKind::Int(n) => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::Int(*n),
                    span,
                })
            }
            TokKind::Float(f) => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::Float(*f),
                    span,
                })
            }
            TokKind::Text(s) => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::Text(s.clone()),
                    span,
                })
            }
            TokKind::LParen => {
                self.advance();
                let e = self.parse_expr()?;
                self.expect(&TokKind::RParen, "')'")?;
                Ok(e)
            }
            TokKind::LBracket => {
                self.advance();
                let mut items = Vec::new();
                if !self.eat(&TokKind::RBracket) {
                    loop {
                        let item = self.parse_expr()?;
                        if items.is_empty() && self.check_word("coli") {
                            self.advance();
                            let (a, _) = self.raw_ident("jeneng variabel komprehensi")?;
                            let (key, value) = if self.eat(&TokKind::Comma) {
                                let (b, _) = self.raw_ident("jeneng variabel komprehensi")?;
                                (Some(a), b)
                            } else {
                                (None, a)
                            };
                            self.expect_word("ing")?;
                            let iterable = self.parse_expr()?;
                            let guard = if self.check_word("nek") {
                                self.advance();
                                Some(Box::new(self.parse_expr()?))
                            } else {
                                None
                            };
                            self.expect(&TokKind::RBracket, "']'")?;
                            return Ok(Expr {
                                kind: ExprKind::ListComp {
                                    element: Box::new(item),
                                    key,
                                    value,
                                    iterable: Box::new(iterable),
                                    guard,
                                },
                                span,
                            });
                        }
                        items.push(item);
                        if self.eat(&TokKind::Comma) {
                            if self.eat(&TokKind::RBracket) {
                                break;
                            }
                            continue;
                        }
                        self.expect(&TokKind::RBracket, "']'")?;
                        break;
                    }
                }
                Ok(Expr {
                    kind: ExprKind::Array(items),
                    span,
                })
            }
            TokKind::LBrace => self.parse_object_literal(span),
            TokKind::Ident(word) => {
                let word = word.clone();
                match word.as_str() {
                    "iyo" => {
                        self.advance();
                        Ok(Expr {
                            kind: ExprKind::Bool(true),
                            span,
                        })
                    }
                    "ora" => {
                        self.advance();
                        Ok(Expr {
                            kind: ExprKind::Bool(false),
                            span,
                        })
                    }
                    "kosong" => {
                        self.advance();
                        Ok(Expr {
                            kind: ExprKind::Null,
                            span,
                        })
                    }
                    "iki" => {
                        self.advance();
                        Ok(Expr {
                            kind: ExprKind::This,
                            span,
                        })
                    }
                    "gawe" => {
                        self.advance();
                        let params = self.parse_params()?;
                        let ret_type = if self.eat(&TokKind::Colon) {
                            Some(self.parse_type_name()?)
                        } else {
                            None
                        };
                        let body = self.parse_block()?;
                        Ok(Expr {
                            kind: ExprKind::Lambda {
                                params,
                                ret_type,
                                body,
                            },
                            span,
                        })
                    }
                    "anyar" => {
                        self.advance();
                        let class = self.parse_type_name()?;
                        self.expect(&TokKind::LParen, "'('")?;
                        let (args, named) = self.parse_call_args_after_lparen()?;
                        if !named.is_empty() {
                            return Err(self.err_here("'anyar' ora ndhukung argumen jeneng"));
                        }
                        Ok(Expr {
                            kind: ExprKind::New { class, args },
                            span,
                        })
                    }
                    "turunan" => {
                        self.advance();
                        if self.eat(&TokKind::Dot) {
                            let (name, _) = self.raw_ident("jeneng metode")?;
                            self.expect(&TokKind::LParen, "'('")?;
                            let (args, named) = self.parse_call_args_after_lparen()?;
                            if !named.is_empty() {
                                return Err(self.err_here("'turunan' ora ndhukung argumen jeneng"));
                            }
                            Ok(Expr {
                                kind: ExprKind::SuperMethod { name, args },
                                span,
                            })
                        } else {
                            self.expect(&TokKind::LParen, "'('")?;
                            let (args, named) = self.parse_call_args_after_lparen()?;
                            if !named.is_empty() {
                                return Err(self.err_here("'turunan' ora ndhukung argumen jeneng"));
                            }
                            Ok(Expr {
                                kind: ExprKind::SuperCall { args },
                                span,
                            })
                        }
                    }
                    "nek" => {
                        self.advance();
                        let cond = self.parse_expr()?;
                        self.expect(&TokKind::LBrace, "'{'")?;
                        let then_expr = self.parse_expr()?;
                        self.expect(&TokKind::RBrace, "'}'")?;
                        if !self.eat_word("nekora") {
                            return Err(self.err_here("ekspresi nek butuh 'nekora'"));
                        }
                        self.expect(&TokKind::LBrace, "'{'")?;
                        let else_expr = self.parse_expr()?;
                        self.expect(&TokKind::RBrace, "'}'")?;
                        Ok(Expr {
                            kind: ExprKind::Ternary {
                                cond: Box::new(cond),
                                then_expr: Box::new(then_expr),
                                else_expr: Box::new(else_expr),
                            },
                            span,
                        })
                    }
                    _ if lang::is_keyword(&word) => Err(Diag::at(
                        span,
                        format!("'{}' ora kena dadi ekspresi ing kene", word),
                    )),
                    _ => {
                        self.advance();
                        Ok(Expr {
                            kind: ExprKind::Ident(word),
                            span,
                        })
                    }
                }
            }
            _ => Err(Diag::at(span, "ekspresi ora valid")),
        }
    }

    fn parse_object_literal(&mut self, span: Span) -> Result<Expr> {
        self.expect(&TokKind::LBrace, "'{'")?;
        let mut entries = Vec::new();
        if !self.eat(&TokKind::RBrace) {
            loop {
                let (key, key_is_text) = match self.peek_kind().clone() {
                    TokKind::Text(s) => {
                        self.advance();
                        (s, true)
                    }
                    TokKind::Ident(s) => {
                        self.advance();
                        (s, false)
                    }
                    _ => return Err(self.err_here("kunci objek kudu teks utawa jeneng")),
                };
                self.expect(&TokKind::Colon, "':'")?;
                let value = self.parse_expr()?;
                if entries.is_empty() && self.check_word("coli") {
                    self.advance();
                    let (key_var, _) = self.raw_ident("jeneng variabel komprehensi")?;
                    self.expect(&TokKind::Comma, "','")?;
                    let (value_var, _) = self.raw_ident("jeneng variabel komprehensi")?;
                    self.expect_word("ing")?;
                    let iterable = self.parse_expr()?;
                    let guard = if self.check_word("nek") {
                        self.advance();
                        Some(Box::new(self.parse_expr()?))
                    } else {
                        None
                    };
                    self.expect(&TokKind::RBrace, "'}'")?;
                    let key_expr = if key_is_text {
                        Expr {
                            kind: ExprKind::Text(key),
                            span,
                        }
                    } else {
                        Expr {
                            kind: ExprKind::Ident(key),
                            span,
                        }
                    };
                    return Ok(Expr {
                        kind: ExprKind::ObjectComp {
                            key: Box::new(key_expr),
                            value: Box::new(value),
                            key_var,
                            value_var,
                            iterable: Box::new(iterable),
                            guard,
                        },
                        span,
                    });
                }
                entries.push((key, value));
                if self.eat(&TokKind::Comma) {
                    if self.eat(&TokKind::RBrace) {
                        break;
                    }
                    continue;
                }
                self.expect(&TokKind::RBrace, "'}'")?;
                break;
            }
        }
        Ok(Expr {
            kind: ExprKind::Object(entries),
            span,
        })
    }

    fn parse_call_args_after_lparen(&mut self) -> Result<(Vec<Expr>, Vec<NamedArg>)> {
        let mut args = Vec::new();
        let mut named = Vec::new();
        if self.eat(&TokKind::RParen) {
            return Ok((args, named));
        }
        loop {
            let is_named = matches!(self.peek_kind(), TokKind::Ident(_))
                && matches!(
                    self.toks.get(self.pos + 1).map(|t| &t.kind),
                    Some(TokKind::Colon)
                );
            if is_named {
                let TokKind::Ident(name) = self.peek_kind().clone() else {
                    unreachable!();
                };
                self.advance();
                self.expect(&TokKind::Colon, "':'")?;
                let value = self.parse_expr()?;
                named.push(NamedArg { name, value });
            } else {
                if !named.is_empty() {
                    return Err(self.err_here(
                        "argumen posisional ora kena sawise argumen jeneng",
                    ));
                }
                args.push(self.parse_expr()?);
            }
            if self.eat(&TokKind::Comma) {
                if self.eat(&TokKind::RParen) {
                    break;
                }
                continue;
            }
            self.expect(&TokKind::RParen, "')'")?;
            break;
        }
        Ok((args, named))
    }
}



/// Statement panggilan metode tanpa argumen: `x.nama()`.
fn method_call_stmt(name: &str, method: &str, span: Span) -> Stmt {
    let object = Expr {
        kind: ExprKind::Ident(name.to_string()),
        span,
    };
    let field = Expr {
        kind: ExprKind::Field {
            object: Box::new(object),
            field: method.to_string(),
        },
        span,
    };
    let call = Expr {
        kind: ExprKind::Call {
            callee: Box::new(field),
            args: Vec::new(),
            named: Vec::new(),
        },
        span,
    };
    Stmt {
        kind: StmtKind::Expr(call),
        span,
    }
}
