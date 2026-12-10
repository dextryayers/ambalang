use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub line: usize,
    pub col: usize,
}

impl Span {
    pub fn new(line: usize, col: usize) -> Self {
        Span { line, col }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Public,
    Private,
    Protected,
}

#[derive(Clone, Debug)]
pub struct ModuleAst {
    pub path: PathBuf,
    pub package: Option<PackageDecl>,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug)]
pub struct Item {
    pub exported: bool,
    pub kind: ItemKind,
}

#[derive(Clone, Debug)]
pub enum ItemKind {
    Import(ImportDecl),
    Function(Function),
    Class(Class),
    Enum(EnumDecl),
    TypeAlias(TypeAlias),
    Stmt(Stmt),
}

#[derive(Clone, Debug)]
pub struct PackageDecl {
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct ImportDecl {
    pub path: String,
    pub alias: Option<String>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct Function {
    pub name: String,
    pub params: Vec<Param>,
    pub ret_type: Option<String>,
    pub body: Vec<Stmt>,
    pub is_async: bool,
    pub access: Access,
    pub span: Span,
    /// `gawe f();` tanpa badan: mung deklarasi, biasane ing berkas `.sirah`.
    pub is_decl: bool,
}

#[derive(Clone, Debug)]
pub struct Param {
    pub name: String,
    pub type_ann: Option<String>,
    pub default: Option<Expr>,
    pub variadic: bool,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct Class {
    pub name: String,
    pub parent: Option<String>,
    pub fields: Vec<ClassField>,
    pub methods: Vec<Function>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct ClassField {
    pub name: String,
    pub mutable: bool,
    pub type_ann: Option<String>,
    pub init: Option<Expr>,
    pub access: Access,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct EnumDecl {
    pub name: String,
    pub variants: Vec<EnumVariant>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct EnumVariant {
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct TypeAlias {
    pub name: String,
    pub target: String,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum StmtKind {
    VarDecl {
        mutable: bool,
        name: String,
        type_ann: Option<String>,
        init: Option<Expr>,
    },
    /// `muwani [a, b] = xs` utawa `muwani {kunci: jeneng} = o`.
    Destructure {
        mutable: bool,
        init: Expr,
        /// (kunci objek, jeneng variabel); kunci `None` = indeks larik.
        targets: Vec<(Option<String>, String)>,
    },
    Block(Vec<Stmt>),
    If {
        cond: Expr,
        then_branch: Vec<Stmt>,
        else_branch: Option<Box<Stmt>>,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
    },
    ForEach {
        key: Option<String>,
        value: String,
        iterable: Expr,
        body: Vec<Stmt>,
    },
    DoUntil {
        cond: Expr,
        body: Vec<Stmt>,
    },
    Break,
    Continue,
    BreakLabel(String),
    ContinueLabel(String),
    Labeled {
        label: String,
        body: Box<Stmt>,
    },
    Return(Option<Expr>),
    Try {
        body: Vec<Stmt>,
        catch: Option<Catch>,
        finally: Option<Vec<Stmt>>,
    },
    Throw(Expr),
    Fatal(Expr),
    Match {
        value: Expr,
        arms: Vec<MatchArm>,
        default: Option<Vec<Stmt>>,
    },
    Gas(Expr),
    Exit(Option<Expr>),
    Baku(Vec<Stmt>),
    Expr(Expr),
}

#[derive(Clone, Debug)]
pub struct Catch {
    pub binding: Option<String>,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Debug)]
pub struct NamedArg {
    pub name: String,
    pub value: Expr,
}

#[derive(Clone, Debug)]
pub struct MatchArm {
    pub patterns: Vec<Pattern>,
    pub guard: Option<Expr>,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Debug)]
pub enum Pattern {
    Wildcard,
    Bind(String),
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    Array(Vec<Pattern>),
    Object(Vec<(String, Pattern)>),
    Enum {
        enum_name: String,
        variant: String,
    },
}

#[derive(Clone, Debug)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum ExprKind {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    Ident(String),
    Array(Vec<Expr>),
    Object(Vec<(String, Expr)>),
    /// `[elemen coli x ing iterable nek guard]`
    ListComp {
        element: Box<Expr>,
        key: Option<String>,
        value: String,
        iterable: Box<Expr>,
        guard: Option<Box<Expr>>,
    },
    /// `{kunci: nilai coli k, v ing iterable nek guard}`
    ObjectComp {
        key: Box<Expr>,
        value: Box<Expr>,
        key_var: String,
        value_var: String,
        iterable: Box<Expr>,
        guard: Option<Box<Expr>>,
    },
    Unary {
        op: UnOp,
        expr: Box<Expr>,
    },
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    /// `a nek kondisi nekora b`
    Ternary {
        cond: Box<Expr>,
        then_expr: Box<Expr>,
        else_expr: Box<Expr>,
    },
    Logical {
        op: LogicalOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Assign {
        op: AssignOp,
        target: Box<Expr>,
        value: Box<Expr>,
    },
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
        named: Vec<NamedArg>,
    },
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
    },
    Slice {
        object: Box<Expr>,
        start: Option<Box<Expr>>,
        end: Option<Box<Expr>>,
        inclusive: bool,
    },
    Range {
        start: Box<Expr>,
        end: Box<Expr>,
        inclusive: bool,
    },
    Field {
        object: Box<Expr>,
        field: String,
    },
    New {
        class: String,
        args: Vec<Expr>,
    },
    SuperCall {
        args: Vec<Expr>,
    },
    SuperMethod {
        name: String,
        args: Vec<Expr>,
    },
    This,
    Cast {
        expr: Box<Expr>,
        target: String,
        checked: bool,
    },
    /// `cangkeman { ... }` minangka ekspresi: asil saben cabang dadi larik.
    Cangkeman(Vec<Stmt>),
    /// `gawe (param) : tipe { ... }` minangka ekspresi.
    Lambda {
        params: Vec<Param>,
        ret_type: Option<String>,
        body: Vec<Stmt>,
    },
    TypeOf(Box<Expr>),
    Await(Box<Expr>),
    Promise(Box<Expr>),
    Address(Box<Expr>),
    Deref(Box<Expr>),
    Borrow {
        mutable: bool,
        expr: Box<Expr>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Pos,
    Not,
    BitNot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    In,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogicalOp {
    And,
    Or,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssignOp {
    Assign,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
}
