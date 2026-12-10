//! Optimasi AST sing ora ngganti semantik.
//!
//! Pass iki ditindakake sawise type check lan borrow check, sadurunge codegen.
//! Sing dioptimalake: konstanta aritmetika/perbandingan, cabang ternary
//! konstan, short-circuit logika, identitas aljabar sing aman, lan cabang
//! `nek`/`muter` sing ora bisa dieksekusi.

use crate::ast::*;
use crate::program::Program;

pub fn optimize_program(program: &mut Program) {
    for module in &mut program.modules {
        for item in &mut module.ast.items {
            optimize_item(item);
        }
    }
}

fn optimize_item(item: &mut Item) {
    match &mut item.kind {
        ItemKind::Function(function) => optimize_function(function),
        ItemKind::Class(class) => {
            for field in &mut class.fields {
                let span = field.span;
                if let Some(init) = &mut field.init {
                    *init = optimize_expr(std::mem::replace(
                        init,
                        Expr {
                            kind: ExprKind::Null,
                            span,
                        },
                    ));
                }
            }
            for method in &mut class.methods {
                optimize_function(method);
            }
        }
        ItemKind::Stmt(stmt) => {
            let span = stmt.span;
            let owned = std::mem::replace(
                stmt,
                Stmt {
                    kind: StmtKind::Block(Vec::new()),
                    span,
                },
            );
            *stmt = optimize_stmt(owned);
        }
        _ => {}
    }
}

fn optimize_function(function: &mut Function) {
    for param in &mut function.params {
        let span = param.span;
        if let Some(default) = &mut param.default {
            *default = optimize_expr(std::mem::replace(
                default,
                Expr {
                    kind: ExprKind::Null,
                    span,
                },
            ));
        }
    }
    let body = std::mem::take(&mut function.body);
    function.body = body.into_iter().map(optimize_stmt).collect();
}

fn optimize_stmt(stmt: Stmt) -> Stmt {
    let span = stmt.span;
    let kind = match stmt.kind {
        StmtKind::VarDecl {
            mutable,
            name,
            type_ann,
            init,
        } => StmtKind::VarDecl {
            mutable,
            name,
            type_ann,
            init: init.map(optimize_expr),
        },
        StmtKind::Destructure {
            mutable,
            init,
            targets,
        } => StmtKind::Destructure {
            mutable,
            init: optimize_expr(init),
            targets,
        },
        StmtKind::Block(body) => StmtKind::Block(body.into_iter().map(optimize_stmt).collect()),
        StmtKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            let cond = optimize_expr(cond);
            let then_branch: Vec<Stmt> = then_branch.into_iter().map(optimize_stmt).collect();
            let else_branch = else_branch.map(|branch| Box::new(optimize_stmt(*branch)));
            match &cond.kind {
                ExprKind::Bool(true) => return Stmt { kind: StmtKind::Block(then_branch), span },
                ExprKind::Bool(false) => {
                    return match else_branch {
                        Some(branch) => *branch,
                        None => Stmt {
                            kind: StmtKind::Block(Vec::new()),
                            span,
                        },
                    }
                }
                _ => {}
            }
            StmtKind::If {
                cond,
                then_branch,
                else_branch,
            }
        }
        StmtKind::While { cond, body } => {
            let cond = optimize_expr(cond);
            let body: Vec<Stmt> = body.into_iter().map(optimize_stmt).collect();
            if matches!(cond.kind, ExprKind::Bool(false)) {
                return Stmt {
                    kind: StmtKind::Block(Vec::new()),
                    span,
                };
            }
            StmtKind::While { cond, body }
        }
        StmtKind::ForEach {
            key,
            value,
            iterable,
            body,
        } => StmtKind::ForEach {
            key,
            value,
            iterable: optimize_expr(iterable),
            body: body.into_iter().map(optimize_stmt).collect(),
        },
        StmtKind::DoUntil { cond, body } => StmtKind::DoUntil {
            cond: optimize_expr(cond),
            body: body.into_iter().map(optimize_stmt).collect(),
        },
        StmtKind::Break => StmtKind::Break,
        StmtKind::Continue => StmtKind::Continue,
        StmtKind::BreakLabel(label) => StmtKind::BreakLabel(label),
        StmtKind::ContinueLabel(label) => StmtKind::ContinueLabel(label),
        StmtKind::Labeled { label, body } => StmtKind::Labeled {
            label,
            body: Box::new(optimize_stmt(*body)),
        },
        StmtKind::Return(value) => StmtKind::Return(value.map(optimize_expr)),
        StmtKind::Try {
            body,
            catch,
            finally,
        } => StmtKind::Try {
            body: body.into_iter().map(optimize_stmt).collect(),
            catch: catch.map(|catch| Catch {
                binding: catch.binding,
                body: catch.body.into_iter().map(optimize_stmt).collect(),
            }),
            finally: finally.map(|stmts| stmts.into_iter().map(optimize_stmt).collect()),
        },
        StmtKind::Throw(value) => StmtKind::Throw(optimize_expr(value)),
        StmtKind::Fatal(value) => StmtKind::Fatal(optimize_expr(value)),
        StmtKind::Match {
            value,
            arms,
            default,
        } => StmtKind::Match {
            value: optimize_expr(value),
            arms: arms
                .into_iter()
                .map(|arm| MatchArm {
                    patterns: arm.patterns,
                    guard: arm.guard.map(optimize_expr),
                    body: arm.body.into_iter().map(optimize_stmt).collect(),
                })
                .collect(),
            default: default.map(|stmts| stmts.into_iter().map(optimize_stmt).collect()),
        },
        StmtKind::Gas(value) => StmtKind::Gas(optimize_expr(value)),
        StmtKind::Cangkeman(body) => {
            StmtKind::Cangkeman(body.into_iter().map(optimize_stmt).collect())
        }
        StmtKind::Exit(value) => StmtKind::Exit(value.map(optimize_expr)),
        StmtKind::Baku(body) => StmtKind::Baku(body.into_iter().map(optimize_stmt).collect()),
        StmtKind::Expr(expr) => StmtKind::Expr(optimize_expr(expr)),
    };
    Stmt { kind, span }
}

fn optimize_expr(expr: Expr) -> Expr {
    let span = expr.span;
    let kind = match expr.kind {
        ExprKind::Array(items) => ExprKind::Array(items.into_iter().map(optimize_expr).collect()),
        ExprKind::Object(entries) => ExprKind::Object(
            entries
                .into_iter()
                .map(|(key, value)| (key, optimize_expr(value)))
                .collect(),
        ),
        ExprKind::ListComp {
            element,
            key,
            value,
            iterable,
            guard,
        } => ExprKind::ListComp {
            element: Box::new(optimize_expr(*element)),
            key,
            value,
            iterable: Box::new(optimize_expr(*iterable)),
            guard: guard.map(|guard| Box::new(optimize_expr(*guard))),
        },
        ExprKind::ObjectComp {
            key,
            value,
            key_var,
            value_var,
            iterable,
            guard,
        } => ExprKind::ObjectComp {
            key: Box::new(optimize_expr(*key)),
            value: Box::new(optimize_expr(*value)),
            key_var,
            value_var,
            iterable: Box::new(optimize_expr(*iterable)),
            guard: guard.map(|guard| Box::new(optimize_expr(*guard))),
        },
        ExprKind::Unary { op, expr } => ExprKind::Unary {
            op,
            expr: Box::new(optimize_expr(*expr)),
        },
        ExprKind::Binary { op, left, right } => ExprKind::Binary {
            op,
            left: Box::new(optimize_expr(*left)),
            right: Box::new(optimize_expr(*right)),
        },
        ExprKind::Ternary {
            cond,
            then_expr,
            else_expr,
        } => ExprKind::Ternary {
            cond: Box::new(optimize_expr(*cond)),
            then_expr: Box::new(optimize_expr(*then_expr)),
            else_expr: Box::new(optimize_expr(*else_expr)),
        },
        ExprKind::Logical { op, left, right } => ExprKind::Logical {
            op,
            left: Box::new(optimize_expr(*left)),
            right: Box::new(optimize_expr(*right)),
        },
        ExprKind::Assign { op, target, value } => ExprKind::Assign {
            op,
            target: Box::new(optimize_expr(*target)),
            value: Box::new(optimize_expr(*value)),
        },
        ExprKind::Call {
            callee,
            args,
            named,
        } => ExprKind::Call {
            callee: Box::new(optimize_expr(*callee)),
            args: args.into_iter().map(optimize_expr).collect(),
            named: named
                .into_iter()
                .map(|arg| NamedArg {
                    name: arg.name,
                    value: optimize_expr(arg.value),
                })
                .collect(),
        },
        ExprKind::Index { object, index } => ExprKind::Index {
            object: Box::new(optimize_expr(*object)),
            index: Box::new(optimize_expr(*index)),
        },
        ExprKind::Slice {
            object,
            start,
            end,
            inclusive,
        } => ExprKind::Slice {
            object: Box::new(optimize_expr(*object)),
            start: start.map(|expr| Box::new(optimize_expr(*expr))),
            end: end.map(|expr| Box::new(optimize_expr(*expr))),
            inclusive,
        },
        ExprKind::Range {
            start,
            end,
            inclusive,
        } => ExprKind::Range {
            start: Box::new(optimize_expr(*start)),
            end: Box::new(optimize_expr(*end)),
            inclusive,
        },
        ExprKind::Field { object, field } => ExprKind::Field {
            object: Box::new(optimize_expr(*object)),
            field,
        },
        ExprKind::New { class, args } => ExprKind::New {
            class,
            args: args.into_iter().map(optimize_expr).collect(),
        },
        ExprKind::SuperCall { args } => ExprKind::SuperCall {
            args: args.into_iter().map(optimize_expr).collect(),
        },
        ExprKind::SuperMethod { name, args } => ExprKind::SuperMethod {
            name,
            args: args.into_iter().map(optimize_expr).collect(),
        },
        ExprKind::Cast {
            expr,
            target,
            checked,
        } => ExprKind::Cast {
            expr: Box::new(optimize_expr(*expr)),
            target,
            checked,
        },
        ExprKind::Lambda {
            params,
            ret_type,
            body,
        } => ExprKind::Lambda {
            params: params
                .into_iter()
                .map(|param| Param {
                    name: param.name,
                    type_ann: param.type_ann,
                    default: param.default.map(optimize_expr),
                    variadic: param.variadic,
                    span: param.span,
                })
                .collect(),
            ret_type,
            body: body.into_iter().map(optimize_stmt).collect(),
        },
        ExprKind::TypeOf(inner) => ExprKind::TypeOf(Box::new(optimize_expr(*inner))),
        ExprKind::Await(inner) => ExprKind::Await(Box::new(optimize_expr(*inner))),
        ExprKind::Promise(inner) => ExprKind::Promise(Box::new(optimize_expr(*inner))),
        ExprKind::Address(inner) => ExprKind::Address(Box::new(optimize_expr(*inner))),
        ExprKind::Deref(inner) => ExprKind::Deref(Box::new(optimize_expr(*inner))),
        ExprKind::Borrow { mutable, expr } => ExprKind::Borrow {
            mutable,
            expr: Box::new(optimize_expr(*expr)),
        },
        other => other,
    };

    let expr = Expr { kind, span };
    fold_expr(expr)
}

enum Number {
    Int(i64),
    Float(f64),
}

fn number(expr: &Expr) -> Option<Number> {
    match expr.kind {
        ExprKind::Int(value) => Some(Number::Int(value)),
        ExprKind::Float(value) => Some(Number::Float(value)),
        _ => None,
    }
}

fn number_expr(value: Number, span: Span) -> Expr {
    match value {
        Number::Int(value) => Expr {
            kind: ExprKind::Int(value),
            span,
        },
        Number::Float(value) => Expr {
            kind: ExprKind::Float(value),
            span,
        },
    }
}

fn boolean(expr: &Expr) -> Option<bool> {
    match expr.kind {
        ExprKind::Bool(value) => Some(value),
        _ => None,
    }
}

fn fold_expr(expr: Expr) -> Expr {
    let span = expr.span;
    match &expr.kind {
        ExprKind::Unary { op, expr: inner } => {
            let folded = match (op, &inner.kind) {
                (UnOp::Neg, ExprKind::Int(value)) => value.checked_neg().map(Number::Int),
                (UnOp::Neg, ExprKind::Float(value)) => Some(Number::Float(-value)),
                (UnOp::Pos, ExprKind::Int(value)) => Some(Number::Int(*value)),
                (UnOp::Pos, ExprKind::Float(value)) => Some(Number::Float(*value)),
                (UnOp::Not, ExprKind::Bool(value)) => {
                    return Expr {
                        kind: ExprKind::Bool(!value),
                        span,
                    }
                }
                (UnOp::BitNot, ExprKind::Int(value)) => Some(Number::Int(!value)),
                _ => None,
            };
            match folded {
                Some(value) => number_expr(value, span),
                None => expr,
            }
        }
        ExprKind::Binary { op, left, right } => {
            if let Some(kind) = fold_binary(*op, left, right) {
                return Expr { kind, span };
            }
            match (op, &left.kind, &right.kind) {
                (BinOp::Add, _, ExprKind::Int(0)) => (**left).clone(),
                (BinOp::Add, ExprKind::Int(0), _) => (**right).clone(),
                (BinOp::Sub, _, ExprKind::Int(0)) => (**left).clone(),
                (BinOp::Mul, _, ExprKind::Int(1)) => (**left).clone(),
                (BinOp::Mul, ExprKind::Int(1), _) => (**right).clone(),
                (BinOp::Div, _, ExprKind::Int(1)) => (**left).clone(),
                _ => expr,
            }
        }
        ExprKind::Logical { op, left, right } => match (op, boolean(left), boolean(right)) {
            (LogicalOp::And, Some(false), _) => Expr {
                kind: ExprKind::Bool(false),
                span,
            },
            (LogicalOp::And, Some(true), _) => (**right).clone(),
            (LogicalOp::Or, Some(true), _) => Expr {
                kind: ExprKind::Bool(true),
                span,
            },
            (LogicalOp::Or, Some(false), _) => (**right).clone(),
            _ => expr,
        },
        ExprKind::Ternary {
            cond,
            then_expr,
            else_expr,
        } => match boolean(cond) {
            Some(true) => (**then_expr).clone(),
            Some(false) => (**else_expr).clone(),
            None => expr,
        },
        _ => expr,
    }
}

fn fold_binary(op: BinOp, left: &Expr, right: &Expr) -> Option<ExprKind> {
    if let (Some(a), Some(b)) = (number(left), number(right)) {
        let folded = match (op, a, b) {
            (BinOp::Add, Number::Int(a), Number::Int(b)) => a.checked_add(b).map(Number::Int),
            (BinOp::Sub, Number::Int(a), Number::Int(b)) => a.checked_sub(b).map(Number::Int),
            (BinOp::Mul, Number::Int(a), Number::Int(b)) => a.checked_mul(b).map(Number::Int),
            (BinOp::Div, Number::Int(_), Number::Int(0)) => None,
            (BinOp::Div, Number::Int(a), Number::Int(b)) => a.checked_div(b).map(Number::Int),
            (BinOp::Mod, Number::Int(_), Number::Int(0)) => None,
            (BinOp::Mod, Number::Int(a), Number::Int(b)) => a.checked_rem(b).map(Number::Int),
            (BinOp::Pow, Number::Int(a), Number::Int(b)) => {
                u32::try_from(b).ok().and_then(|exp| a.checked_pow(exp)).map(Number::Int)
            }
            (BinOp::Add, Number::Float(a), Number::Float(b)) => Some(Number::Float(a + b)),
            (BinOp::Sub, Number::Float(a), Number::Float(b)) => Some(Number::Float(a - b)),
            (BinOp::Mul, Number::Float(a), Number::Float(b)) => Some(Number::Float(a * b)),
            (BinOp::Div, Number::Float(a), Number::Float(b)) => Some(Number::Float(a / b)),
            (BinOp::Mod, Number::Float(a), Number::Float(b)) => Some(Number::Float(a % b)),
            (BinOp::Pow, Number::Float(a), Number::Float(b)) => Some(Number::Float(a.powf(b))),
            _ => None,
        };
        if let Some(value) = folded {
            if let Number::Float(f) = value {
                if !f.is_finite() {
                    return None;
                }
            }
            return Some(number_expr(value, Span::new(1, 1)).kind);
        }
    }

    match op {
        BinOp::Eq | BinOp::Ne => {
            let equal = match (&left.kind, &right.kind) {
                (ExprKind::Int(a), ExprKind::Int(b)) => Some(a == b),
                (ExprKind::Float(a), ExprKind::Float(b)) => Some(a == b),
                (ExprKind::Text(a), ExprKind::Text(b)) => Some(a == b),
                (ExprKind::Bool(a), ExprKind::Bool(b)) => Some(a == b),
                (ExprKind::Null, ExprKind::Null) => Some(true),
                _ => None,
            }?;
            Some(ExprKind::Bool(if op == BinOp::Eq { equal } else { !equal }))
        }
        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            let ordering = match (&left.kind, &right.kind) {
                (ExprKind::Int(a), ExprKind::Int(b)) => Some(a.cmp(b)),
                (ExprKind::Float(a), ExprKind::Float(b)) => a.partial_cmp(b),
                _ => None,
            }?;
            let result = match op {
                BinOp::Lt => ordering.is_lt(),
                BinOp::Le => ordering.is_le(),
                BinOp::Gt => ordering.is_gt(),
                BinOp::Ge => ordering.is_ge(),
                _ => unreachable!(),
            };
            Some(ExprKind::Bool(result))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn int(value: i64) -> Expr {
        Expr { kind: ExprKind::Int(value), span: Span::new(1, 1) }
    }

    fn ident(name: &str) -> Expr {
        Expr { kind: ExprKind::Ident(name.to_string()), span: Span::new(1, 1) }
    }

    fn binary(op: BinOp, left: Expr, right: Expr) -> Expr {
        Expr {
            kind: ExprKind::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            },
            span: Span::new(1, 1),
        }
    }

    #[test]
    fn folds_numeric_constants_and_comparisons() {
        let folded = optimize_expr(binary(BinOp::Add, int(2), int(3)));
        assert!(matches!(folded.kind, ExprKind::Int(5)));
        let folded = optimize_expr(binary(BinOp::Lt, int(2), int(3)));
        assert!(matches!(folded.kind, ExprKind::Bool(true)));
        let folded = optimize_expr(binary(BinOp::Div, int(2), int(0)));
        assert!(matches!(folded.kind, ExprKind::Binary { .. }));
    }

    #[test]
    fn folds_ternary_and_logical_short_circuit() {
        let call = Expr {
            kind: ExprKind::Call {
                callee: Box::new(ident("f")),
                args: Vec::new(),
                named: Vec::new(),
            },
            span: Span::new(1, 1),
        };
        let ternary = Expr {
            kind: ExprKind::Ternary {
                cond: Box::new(Expr { kind: ExprKind::Bool(true), span: Span::new(1, 1) }),
                then_expr: Box::new(int(1)),
                else_expr: Box::new(int(2)),
            },
            span: Span::new(1, 1),
        };
        assert!(matches!(optimize_expr(ternary).kind, ExprKind::Int(1)));

        let and_false = Expr {
            kind: ExprKind::Logical {
                op: LogicalOp::And,
                left: Box::new(Expr { kind: ExprKind::Bool(false), span: Span::new(1, 1) }),
                right: Box::new(call.clone()),
            },
            span: Span::new(1, 1),
        };
        assert!(matches!(optimize_expr(and_false).kind, ExprKind::Bool(false)));

        let and_true = Expr {
            kind: ExprKind::Logical {
                op: LogicalOp::And,
                left: Box::new(Expr { kind: ExprKind::Bool(true), span: Span::new(1, 1) }),
                right: Box::new(call),
            },
            span: Span::new(1, 1),
        };
        assert!(matches!(optimize_expr(and_true).kind, ExprKind::Call { .. }));
    }

    #[test]
    fn uses_safe_algebraic_identities() {
        let plus_zero = optimize_expr(binary(BinOp::Add, ident("x"), int(0)));
        assert!(matches!(plus_zero.kind, ExprKind::Ident(ref name) if name == "x"));
        let times_one = optimize_expr(binary(BinOp::Mul, int(1), ident("y")));
        assert!(matches!(times_one.kind, ExprKind::Ident(ref name) if name == "y"));
    }

    #[test]
    fn removes_dead_if_and_while_branches() {
        let dead_if = Stmt {
            kind: StmtKind::If {
                cond: Expr { kind: ExprKind::Bool(false), span: Span::new(1, 1) },
                then_branch: vec![Stmt { kind: StmtKind::Break, span: Span::new(1, 1) }],
                else_branch: None,
            },
            span: Span::new(1, 1),
        };
        assert!(matches!(optimize_stmt(dead_if).kind, StmtKind::Block(ref body) if body.is_empty()));

        let dead_while = Stmt {
            kind: StmtKind::While {
                cond: Expr { kind: ExprKind::Bool(false), span: Span::new(1, 1) },
                body: vec![Stmt { kind: StmtKind::Break, span: Span::new(1, 1) }],
            },
            span: Span::new(1, 1),
        };
        assert!(matches!(optimize_stmt(dead_while).kind, StmtKind::Block(ref body) if body.is_empty()));
    }
}
