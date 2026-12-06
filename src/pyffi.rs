//! Gula sintaks kanggo jembatan Python.
//!
//! `impor_py "numpy" minangka np;` ndadekake `np` minangka modul Python.
//! Sawise parsing, ekspresi sing berakar ing jeneng kasebut diowahi dadi
//! pemanggilan `py_ambil`/`py_panggil`/`py_set`, mula pangguna bisa nulis
//! `np.array([1, 2, 3])` utawa `np.linalg.norm(x)` kanthi gaya Ambalang biasa.

use std::collections::HashSet;

use crate::ast::{
    Expr, ExprKind, Item, ItemKind, MatchArm, ModuleAst, Stmt, StmtKind,
};
use crate::ast::Span;

pub fn rewrite_module(module: &mut ModuleAst, py_names: &HashSet<String>) {
    if py_names.is_empty() {
        return;
    }
    let mut py_vars = py_names.clone();
    for item in &mut module.items {
        rewrite_item(item, &mut py_vars);
    }
}

fn rewrite_item(item: &mut Item, py: &mut HashSet<String>) {
    match &mut item.kind {
        ItemKind::Function(function) => rewrite_stmts(&mut function.body, py),
        ItemKind::Class(class) => {
            for method in &mut class.methods {
                rewrite_stmts(&mut method.body, py);
            }
            for field in &mut class.fields {
                if let Some(init) = &mut field.init {
                    rewrite_expr(init, py);
                }
            }
        }
        ItemKind::Stmt(stmt) => rewrite_stmt(stmt, py),
        ItemKind::Import(_)
        | ItemKind::Package(_)
        | ItemKind::Enum(_)
        | ItemKind::TypeAlias(_) => {}
    }
}

fn rewrite_stmts(stmts: &mut [Stmt], py: &mut HashSet<String>) {
    for stmt in stmts {
        rewrite_stmt(stmt, py);
    }
}

fn rewrite_stmt(stmt: &mut Stmt, py: &mut HashSet<String>) {
    match &mut stmt.kind {
        StmtKind::VarDecl { name, init, .. } => {
            if let Some(init) = init {
                rewrite_expr(init, py);
                if is_py_expr(init, py) {
                    py.insert(name.clone());
                }
            }
        }
        StmtKind::Block(body) | StmtKind::Baku(body) => rewrite_stmts(body, py),
        StmtKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            rewrite_expr(cond, py);
            rewrite_stmts(then_branch, py);
            if let Some(else_branch) = else_branch {
                rewrite_stmt(else_branch, py);
            }
        }
        StmtKind::While { cond, body } => {
            rewrite_expr(cond, py);
            rewrite_stmts(body, py);
        }
        StmtKind::ForEach { iterable, body, .. } => {
            rewrite_expr(iterable, py);
            rewrite_stmts(body, py);
        }
        StmtKind::DoUntil { cond, body } => {
            rewrite_expr(cond, py);
            rewrite_stmts(body, py);
        }
        StmtKind::Labeled { body, .. } => rewrite_stmt(body, py),
        StmtKind::Return(Some(expr))
        | StmtKind::Throw(expr)
        | StmtKind::Fatal(expr)
        | StmtKind::Gas(expr)
        | StmtKind::Exit(Some(expr)) => rewrite_expr(expr, py),
        StmtKind::Return(None) | StmtKind::Exit(None) => {}
        StmtKind::Try {
            body,
            catch,
            finally,
        } => {
            rewrite_stmts(body, py);
            if let Some(catch) = catch {
                rewrite_stmts(&mut catch.body, py);
            }
            if let Some(finally) = finally {
                rewrite_stmts(finally, py);
            }
        }
        StmtKind::Match {
            value,
            arms,
            default,
        } => {
            rewrite_expr(value, py);
            for arm in arms {
                rewrite_arm(arm, py);
            }
            if let Some(default) = default {
                rewrite_stmts(default, py);
            }
        }
        StmtKind::Expr(expr) => rewrite_expr(expr, py),
        StmtKind::Break
        | StmtKind::Continue
        | StmtKind::BreakLabel(_)
        | StmtKind::ContinueLabel(_) => {}
    }
}

fn rewrite_arm(arm: &mut MatchArm, py: &mut HashSet<String>) {
    if let Some(guard) = &mut arm.guard {
        rewrite_expr(guard, py);
    }
    rewrite_stmts(&mut arm.body, py);
}

fn is_py_expr(expr: &Expr, py: &HashSet<String>) -> bool {
    match &expr.kind {
        ExprKind::Ident(name) => py.contains(name),
        ExprKind::Call { callee, .. } => matches!(
            &callee.kind,
            ExprKind::Ident(name)
                if name == "py_ambil" || name == "py_panggil" || name == "py_impor"
        ),
        _ => false,
    }
}

fn make_ident(name: &str, span: Span) -> Expr {
    Expr {
        kind: ExprKind::Ident(name.to_string()),
        span,
    }
}

fn make_text(value: String, span: Span) -> Expr {
    Expr {
        kind: ExprKind::Text(value),
        span,
    }
}

fn make_array(items: Vec<Expr>, span: Span) -> Expr {
    Expr {
        kind: ExprKind::Array(items),
        span,
    }
}

fn make_call(name: &str, args: Vec<Expr>, span: Span) -> Expr {
    Expr {
        kind: ExprKind::Call {
            callee: Box::new(make_ident(name, span)),
            args,
        },
        span,
    }
}

fn rewrite_expr(expr: &mut Expr, py: &HashSet<String>) {
    let span = expr.span;
    let replacement = match &mut expr.kind {
        ExprKind::Field { object, field } => {
            rewrite_expr(object, py);
            if is_py_expr(object, py) {
                let base = (**object).clone();
                let name = field.clone();
                Some(make_call(
                    "py_ambil",
                    vec![base, make_text(name, span)],
                    span,
                ))
            } else {
                None
            }
        }
        ExprKind::Call { callee, args } => {
            for arg in args.iter_mut() {
                rewrite_expr(arg, py);
            }
            match &mut callee.kind {
                ExprKind::Field { object, field } => {
                    rewrite_expr(object, py);
                    if is_py_expr(object, py) {
                        let base = (**object).clone();
                        let name = field.clone();
                        let argv = std::mem::take(args);
                        Some(make_call(
                            "py_panggil",
                            vec![base, make_text(name, span), make_array(argv, span)],
                            span,
                        ))
                    } else {
                        rewrite_expr(callee, py);
                        None
                    }
                }
                _ => {
                    rewrite_expr(callee, py);
                    if is_py_expr(callee, py) {
                        let target = (**callee).clone();
                        let argv = std::mem::take(args);
                        Some(make_call(
                            "py_panggil",
                            vec![
                                target,
                                make_text("__call__".to_string(), span),
                                make_array(argv, span),
                            ],
                            span,
                        ))
                    } else {
                        None
                    }
                }
            }
        }
        ExprKind::Index { object, index } => {
            rewrite_expr(object, py);
            rewrite_expr(index, py);
            if is_py_expr(object, py) {
                let base = (**object).clone();
                let key = (**index).clone();
                Some(make_call(
                    "py_panggil",
                    vec![
                        base,
                        make_text("__getitem__".to_string(), span),
                        make_array(vec![key], span),
                    ],
                    span,
                ))
            } else {
                None
            }
        }
        ExprKind::Assign { op, target, value } => {
            rewrite_expr(value, py);
            let plain = matches!(op, crate::ast::AssignOp::Assign);
            match &mut target.kind {
                ExprKind::Field { object, field } if plain => {
                    rewrite_expr(object, py);
                    if is_py_expr(object, py) {
                        let base = (**object).clone();
                        let name = field.clone();
                        let val = (**value).clone();
                        Some(make_call(
                            "py_set",
                            vec![base, make_text(name, span), val],
                            span,
                        ))
                    } else {
                        rewrite_expr(target, py);
                        None
                    }
                }
                ExprKind::Index { object, index } if plain => {
                    rewrite_expr(object, py);
                    rewrite_expr(index, py);
                    if is_py_expr(object, py) {
                        let base = (**object).clone();
                        let key = (**index).clone();
                        let val = (**value).clone();
                        Some(make_call(
                            "py_panggil",
                            vec![
                                base,
                                make_text("__setitem__".to_string(), span),
                                make_array(vec![key, val], span),
                            ],
                            span,
                        ))
                    } else {
                        None
                    }
                }
                _ => {
                    rewrite_expr(target, py);
                    None
                }
            }
        }
        ExprKind::Array(items) => {
            for item in items {
                rewrite_expr(item, py);
            }
            None
        }
        ExprKind::Object(entries) => {
            for (_, value) in entries {
                rewrite_expr(value, py);
            }
            None
        }
        ExprKind::Unary { expr, .. } => {
            rewrite_expr(expr, py);
            None
        }
        ExprKind::Binary { left, right, .. }
        | ExprKind::Logical { left, right, .. } => {
            rewrite_expr(left, py);
            rewrite_expr(right, py);
            None
        }
        ExprKind::Slice {
            object,
            start,
            end,
            ..
        } => {
            rewrite_expr(object, py);
            if let Some(start) = start {
                rewrite_expr(start, py);
            }
            if let Some(end) = end {
                rewrite_expr(end, py);
            }
            None
        }
        ExprKind::Range { start, end, .. } => {
            rewrite_expr(start, py);
            rewrite_expr(end, py);
            None
        }
        ExprKind::New { args, .. } => {
            for arg in args {
                rewrite_expr(arg, py);
            }
            None
        }
        ExprKind::SuperCall { args } => {
            for arg in args {
                rewrite_expr(arg, py);
            }
            None
        }
        ExprKind::SuperMethod { args, .. } => {
            for arg in args {
                rewrite_expr(arg, py);
            }
            None
        }
        ExprKind::Cast { expr, .. }
        | ExprKind::TypeOf(expr)
        | ExprKind::Await(expr)
        | ExprKind::Promise(expr)
        | ExprKind::Address(expr)
        | ExprKind::Deref(expr) => {
            rewrite_expr(expr, py);
            None
        }
        ExprKind::Borrow { expr, .. } => {
            rewrite_expr(expr, py);
            None
        }
        ExprKind::Null
        | ExprKind::Bool(_)
        | ExprKind::Int(_)
        | ExprKind::Float(_)
        | ExprKind::Text(_)
        | ExprKind::Ident(_)
        | ExprKind::This => None,
    };
    if let Some(new) = replacement {
        *expr = new;
    }
}
