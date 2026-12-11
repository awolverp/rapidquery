//! SQL expression AST definitions.

mod ident;
pub use ident::Ident;
pub use ident::IdentPart;

mod value;
pub use value::Value;
pub use value::ValueSerializer;

/// Row value. The dialect chooses `ROW`, `struct`, or parentheses.
///
/// An empty row is legal only for dialects that accept it. A string stored as
/// an item is a value expression, not a column name.
#[derive(Debug, Clone)]
pub struct Tuple(
    /// Tuple items
    pub Vec<Expr>,
);

impl Tuple {
    /// Expression precedence
    #[inline(always)]
    pub fn precedence(&self) -> u8 {
        0
    }

    /// Performs Python `==`
    #[cfg_attr(feature = "nightly", optimize(speed))]
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.0.len() != other.0.len() {
            return Ok(false);
        }

        for (x, y) in self.0.iter().zip(other.0.iter()) {
            if !x.python_eq(py, y)? {
                return Ok(false);
            }
        }

        Ok(true)
    }
}

/// Unary expression operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, strum::EnumString, strum::IntoStaticStr)]
pub enum UnaryOperator {
    #[strum(ascii_case_insensitive, serialize = "NOT", serialize = "!")]
    Not,
    #[strum(serialize = "+")]
    Plus,
    #[strum(serialize = "-")]
    Minus,
    #[strum(serialize = "~")]
    BitNot,
}

/// Prefix operator: `NOT`, `+`, `-`, or `~`.
///
/// `NOT` is written with a space. The others sit against the operand. Dialects
/// that have no prefix `~` render it as a function.
#[derive(Clone, Debug)]
pub struct Unary {
    /// Unary operator. dialects specify its position and spacing.
    pub operator: UnaryOperator,
    /// Expression
    pub expr: Expr,
}

impl Unary {
    /// Expression precedence
    #[inline]
    pub fn precedence(&self) -> u8 {
        match self.operator {
            UnaryOperator::Not => 6,
            UnaryOperator::Plus | UnaryOperator::Minus | UnaryOperator::BitNot => 1,
        }
    }

    /// Performs Python `==`
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.operator != other.operator {
            return Ok(false);
        }

        self.expr.python_eq(py, &other.expr)
    }
}

/// Binary operator.
#[derive(Debug, Clone, PartialEq, Eq, Hash, strum::EnumString, strum::IntoStaticStr)]
pub enum BinaryOperator {
    #[strum(serialize = "+")]
    Add,
    #[strum(serialize = "-")]
    Sub,
    #[strum(serialize = "*")]
    Mul,
    #[strum(serialize = "/")]
    Div,
    #[strum(serialize = "%")]
    Mod,
    #[strum(serialize = "=")]
    Eq,
    #[strum(serialize = "!=", serialize = "<>")]
    NotEq,
    #[strum(serialize = "<")]
    Lt,
    #[strum(serialize = "<=")]
    LtEq,
    #[strum(serialize = ">")]
    Gt,
    #[strum(serialize = ">=")]
    GtEq,
    #[strum(serialize = "AND", ascii_case_insensitive)]
    And,
    #[strum(serialize = "OR", ascii_case_insensitive)]
    Or,
    #[strum(serialize = "&")]
    BitAnd,
    #[strum(serialize = "|")]
    BitOr,
    #[strum(serialize = "^")]
    BitXor,
    #[strum(serialize = "<<")]
    LShift,
    #[strum(serialize = ">>")]
    RShift,
    #[strum(serialize = "||")]
    StringConcat,
    #[strum(default)]
    Custom(arcstr::ArcStr),
}

impl AsRef<str> for BinaryOperator {
    fn as_ref(&self) -> &str {
        match self {
            Self::Custom(x) => x.as_str(),
            _ => Into::<&'static str>::into(self),
        }
    }
}

/// Infix operation, including arithmetic, comparison, and boolean operators.
#[derive(Clone, Debug)]
pub struct Binary {
    /// Left expression
    pub left: Expr,
    /// Binary operator. Dialects may change its placement and output.
    pub operator: BinaryOperator,
    /// Right expression
    pub right: Expr,
}

impl Binary {
    /// Expression precedence
    #[inline]
    pub fn precedence(&self) -> u8 {
        match self.operator {
            BinaryOperator::Mul | BinaryOperator::Div | BinaryOperator::Mod => 2,
            BinaryOperator::Add | BinaryOperator::Sub => 3,
            BinaryOperator::BitAnd
            | BinaryOperator::BitOr
            | BinaryOperator::BitXor
            | BinaryOperator::LShift
            | BinaryOperator::RShift
            | BinaryOperator::StringConcat => 4,
            BinaryOperator::Eq
            | BinaryOperator::NotEq
            | BinaryOperator::Lt
            | BinaryOperator::LtEq
            | BinaryOperator::Gt
            | BinaryOperator::GtEq
            | BinaryOperator::Custom(_) => 5,
            BinaryOperator::And => 7,
            BinaryOperator::Or => 9,
        }
    }

    /// Performs Python `==`
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.operator != other.operator {
            return Ok(false);
        }

        Ok(self.left.python_eq(py, &other.left)? && self.right.python_eq(py, &other.right)?)
    }
}

/// How `NULL`s are treated in some window/aggregate functions.
///
/// Placement is dialect-specific: postfix `LAG(x) IGNORE NULLS`, or
/// inside the argument list on DuckDB (`LAG(x IGNORE NULLS)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, strum::EnumString, strum::IntoStaticStr)]
pub enum NullTreatment {
    #[strum(serialize = "IGNORE NULLS", ascii_case_insensitive)]
    IgnoreNulls,
    #[strum(serialize = "RESPECT NULLS", ascii_case_insensitive)]
    RespectNulls,
}

/// Function call: name, arguments, `DISTINCT`, filter, and null treatment.
///
/// The name is an [`Ident`]. Arguments are expression nodes. `filter` and
/// `null_treatment` are omitted from the SQL when they are `None`.
#[derive(Clone, Debug)]
pub struct Function {
    /// The function name
    pub name: Ident,
    /// `DISTINCT` keyword
    pub distinct: bool,
    /// The arguments to the function, including any options specified within the
    /// delimiting parentheses.
    pub args: Vec<Expr>,
    /// e.g. `x > 5` in `COUNT(x) FILTER (WHERE x > 5)`
    pub filter: Option<Expr>,
    /// `IGNORE NULLS` / `RESPECT NULLS`.
    pub null_treatment: Option<NullTreatment>,
    // TODO: over, within_group
}

impl Function {
    /// Expression precedence
    #[inline]
    pub fn precedence(&self) -> u8 {
        0
    }

    /// Performs Python `==`
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.name != other.name
            || self.distinct != other.distinct
            || self.null_treatment != other.null_treatment
            || self.args.len() != other.args.len()
        {
            return Ok(false);
        }

        match (&self.filter, &other.filter) {
            (Some(x), Some(y)) => {
                if !x.python_eq(py, y)? {
                    return Ok(false);
                }
            }
            (None, None) => (),
            _ => return Ok(false),
        }

        for (x, y) in self.args.iter().zip(other.args.iter()) {
            if !x.python_eq(py, y)? {
                return Ok(false);
            }
        }

        Ok(true)
    }
}

/// `IS` expression kind
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, strum::EnumString, strum::IntoStaticStr)]
#[strum(ascii_case_insensitive)]
pub enum IsKind {
    #[strum(serialize = "NULL")]
    Null,
    #[strum(serialize = "TRUE")]
    True,
    #[strum(serialize = "FALSE")]
    False,
}

/// `IS` expression: `<expr> IS [NOT] <kind>`
#[derive(Clone, Debug)]
pub struct IsEqual {
    /// Expression
    pub expr: Expr,
    /// Whether this expression is negated
    pub negated: bool,
    /// Kind
    pub kind: IsKind,
}

impl IsEqual {
    /// Expression precedence
    #[inline]
    pub fn precedence(&self) -> u8 {
        5
    }

    /// Performs Python `==`
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.negated != other.negated || self.kind != other.kind {
            return Ok(false);
        }

        self.expr.python_eq(py, &other.expr)
    }
}

/// Null-safe comparison, `IS [NOT] DISTINCT FROM`.
///
/// Either side may be `NULL` without making the predicate unknown. The dialect
/// writes the standard form, a null-safe operator, or rejects the node.
#[derive(Clone, Debug)]
pub struct IsDistinctFrom {
    /// Left expression
    pub left: Expr,
    /// Right expression
    pub right: Expr,
    /// Whether this expression is negated
    pub negated: bool,
}

impl IsDistinctFrom {
    /// Expression precedence
    #[inline]
    pub fn precedence(&self) -> u8 {
        5
    }

    /// Performs Python `==`
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.negated != other.negated {
            return Ok(false);
        }

        Ok(self.left.python_eq(py, &other.left)? && self.right.python_eq(py, &other.right)?)
    }
}

/// Membership test, `expr [NOT] IN (list…)`.
#[derive(Clone, Debug)]
pub struct IsIn {
    /// Expression to test
    pub expr: Expr,
    /// List expression, usually a tuple.
    ///
    /// An empty tuple renders as a boolean literal and does not write `expr`.
    /// `NOT IN` of an empty tuple is the true literal.
    pub list: Expr,
    /// Whether this expression is negated
    pub negated: bool,
}

impl IsIn {
    /// Expression precedence
    #[inline]
    pub fn precedence(&self) -> u8 {
        5
    }

    /// Performs Python `==`
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.negated != other.negated {
            return Ok(false);
        }

        Ok(self.expr.python_eq(py, &other.expr)? && self.list.python_eq(py, &other.list)?)
    }
}

/// Cast to a SQL type name.
#[derive(Clone, Debug)]
pub struct Cast {
    /// Expression
    pub expr: Expr,
    /// Cast to what?
    pub data_type_name: super::data_type::DataType,
}

impl Cast {
    /// Expression precedence
    #[inline]
    pub fn precedence(&self) -> u8 {
        0
    }

    /// Performs Python `==`
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.data_type_name != other.data_type_name {
            return Ok(false);
        }

        self.expr.python_eq(py, &other.expr)
    }
}

/// Inclusive range, `expr [NOT] BETWEEN low AND high`.
///
/// Both bounds are expressions. We parenthesize the whole predicate to prevent
/// problem with some special dialects.
#[derive(Clone, Debug)]
pub struct Between {
    /// Expression, usually a value or an ident.
    pub expr: Expr,
    /// Low expression, usually a value.
    pub low: Expr,
    /// High expression, usually a value.
    pub high: Expr,
    /// Whether this expression is negated
    pub negated: bool,
}

impl Between {
    /// Expression precedence
    #[inline]
    pub fn precedence(&self) -> u8 {
        5
    }

    /// Performs Python `==`
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.negated != other.negated {
            return Ok(false);
        }

        Ok(self.expr.python_eq(py, &other.expr)?
            && self.low.python_eq(py, &other.low)?
            && self.high.python_eq(py, &other.high)?)
    }
}

/// `BOTH` / `LEADING` / `TRAILING` in [`Trim`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, strum::EnumString, strum::IntoStaticStr)]
pub enum TrimWhere {
    #[strum(serialize = "BOTH", ascii_case_insensitive)]
    Both,
    #[strum(serialize = "LEADING", ascii_case_insensitive)]
    Leading,
    #[strum(serialize = "TRAILING", ascii_case_insensitive)]
    Trailing,
}

/// `TRIM` of an expression, from one side, of an optional character set.
///
/// `where_` selects both ends, the leading end, or the trailing end. `characters`
/// is `None` when the call strips spaces. The dialect picks the function name.
#[derive(Clone, Debug)]
pub struct Trim {
    pub expr: Expr,
    pub where_: TrimWhere,
    pub characters: Option<Expr>,
}

impl Trim {
    /// Expression precedence
    #[inline]
    pub fn precedence(&self) -> u8 {
        0
    }

    /// Performs Python `==`
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.where_ != other.where_ {
            return Ok(false);
        }

        match (&self.characters, &other.characters) {
            (Some(x), Some(y)) => {
                if !x.python_eq(py, y)? {
                    return Ok(false);
                }
            }
            (None, None) => (),
            _ => return Ok(false),
        }

        self.expr.python_eq(py, &other.expr)
    }
}

/// `CASE` expression, searched or matched against an operand.
///
/// `operand` is `None` for `CASE WHEN`. Each `when` entry is a condition or
/// comparison value paired with its result.
#[derive(Clone, Debug)]
pub struct Case {
    /// Case operand, usually an ident.
    pub operand: Option<Expr>,
    /// `WHEN` parts: (`condition`, `result`)
    pub when: Vec<(Expr, Expr)>,
    /// `ELSE` part result
    pub else_: Option<Expr>,
}

impl Case {
    /// Expression precedence
    #[inline]
    pub fn precedence(&self) -> u8 {
        0
    }

    /// Performs Python `==`
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.when.len() != other.when.len() {
            return Ok(false);
        }

        match (&self.operand, &other.operand) {
            (Some(x), Some(y)) => {
                if !x.python_eq(py, y)? {
                    return Ok(false);
                }
            }
            (None, None) => (),
            _ => return Ok(false),
        }

        match (&self.else_, &other.else_) {
            (Some(x), Some(y)) => {
                if !x.python_eq(py, y)? {
                    return Ok(false);
                }
            }
            (None, None) => (),
            _ => return Ok(false),
        }

        for (x, y) in self.when.iter().zip(other.when.iter()) {
            if !x.0.python_eq(py, &y.0)? || !x.1.python_eq(py, &y.1)? {
                return Ok(false);
            }
        }

        Ok(true)
    }
}

/// Pattern side of [`Like`]: one expression, or a non-empty ANY list.
#[derive(Clone, Debug)]
pub enum LikePatternKind {
    /// `col LIKE p`
    One(Expr),
    /// `col LIKE ANY …`; never empty.
    Any(Vec<Expr>),
}

/// Pattern predicate: `LIKE`, `ILIKE`, or `LIKE ANY`, plus an optional escape.
#[derive(Clone, Debug)]
pub struct Like {
    /// Whether expression should be case-insensitive
    ///
    /// For case-insensitive expressions, we use `ILIKE` or `LIKE` with `LOWER` function.
    pub case_insensitive: bool,
    /// Whether this expression is negated
    pub negated: bool,
    /// Expression
    pub expr: Expr,
    /// Pattern expression(s)
    pub pattern: LikePatternKind,
    /// Escape character
    pub escape: Option<char>,
}

impl Like {
    /// Expression precedence
    #[inline(always)]
    pub fn precedence(&self) -> u8 {
        5
    }

    /// Performs Python `==`
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.case_insensitive != other.case_insensitive
            || self.negated != other.negated
            || self.escape != other.escape
        {
            return Ok(false);
        }

        match (&self.pattern, &other.pattern) {
            (LikePatternKind::One(x), LikePatternKind::One(y)) => {
                if !x.python_eq(py, y)? {
                    return Ok(false);
                }
            }
            (LikePatternKind::Any(patterns_x), LikePatternKind::Any(patterns_y)) => {
                if patterns_x.len() != patterns_y.len() {
                    return Ok(false);
                }

                for (x, y) in patterns_x.iter().zip(patterns_y.iter()) {
                    if !x.python_eq(py, y)? {
                        return Ok(false);
                    }
                }
            }
            _ => {}
        }

        self.expr.python_eq(py, &other.expr)
    }
}

/// SQL template. Each `{}` slot is filled by one argument expression.
///
/// `{{` and `}}` write a literal brace. The template itself is not escaped.
/// Rendering fails when the number of slots and arguments differ.
#[derive(Clone, Debug)]
pub struct Custom {
    /// The custom SQL
    pub sql: arcstr::ArcStr,
    /// Args to fill templates, usually values
    pub args: Vec<Expr>,
}

impl Custom {
    /// Expression precedence
    #[inline(always)]
    pub fn precedence(&self) -> u8 {
        0
    }

    /// Performs Python `==`
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.args.len() != other.args.len() || self.sql != other.sql {
            return Ok(false);
        }

        for (x, y) in self.args.iter().zip(other.args.iter()) {
            if !x.python_eq(py, y)? {
                return Ok(false);
            }
        }

        Ok(true)
    }
}

// TODO: `Exists`, `InSubquery`, `Subquery`, and `Quantified` (`ANY` /
// `ALL` / `SOME`) once `Query` exists.

/// SQL expression tree.
///
/// # Note
/// GIL should be attached while cloning this type.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum ExprData {
    Ident(Ident),
    Value(Value),
    Tuple(Tuple),
    Unary(Unary),
    Binary(Binary),
    Function(Function),
    IsEqual(IsEqual),
    IsDistinctFrom(IsDistinctFrom),
    IsIn(IsIn),
    Cast(Cast),
    Between(Between),
    Trim(Trim),
    Case(Case),
    Like(Like),
    Custom(Custom),
}

impl ExprData {
    /// Returns expression precedence for `self`.
    ///
    /// Lower is tighter binding.
    #[inline]
    pub fn precedence(&self) -> u8 {
        match self {
            Self::Ident(x) => x.precedence(),
            Self::Value(x) => x.precedence(),
            Self::Tuple(x) => x.precedence(),
            Self::Unary(x) => x.precedence(),
            Self::Binary(x) => x.precedence(),
            Self::Function(x) => x.precedence(),
            Self::IsEqual(x) => x.precedence(),
            Self::IsDistinctFrom(x) => x.precedence(),
            Self::IsIn(x) => x.precedence(),
            Self::Cast(x) => x.precedence(),
            Self::Between(x) => x.precedence(),
            Self::Trim(x) => x.precedence(),
            Self::Case(x) => x.precedence(),
            Self::Like(x) => x.precedence(),
            Self::Custom(x) => x.precedence(),
        }
    }

    /// Performs Python `==`
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        match (self, other) {
            (Self::Ident(x), Self::Ident(y)) => Ok(x == y),
            (Self::Value(x), Self::Value(y)) => x.python_eq(py, y),
            (Self::Tuple(x), Self::Tuple(y)) => x.python_eq(py, y),
            (Self::Unary(x), Self::Unary(y)) => x.python_eq(py, y),
            (Self::Binary(x), Self::Binary(y)) => x.python_eq(py, y),
            (Self::Function(x), Self::Function(y)) => x.python_eq(py, y),
            (Self::IsEqual(x), Self::IsEqual(y)) => x.python_eq(py, y),
            (Self::IsDistinctFrom(x), Self::IsDistinctFrom(y)) => x.python_eq(py, y),
            (Self::IsIn(x), Self::IsIn(y)) => x.python_eq(py, y),
            (Self::Cast(x), Self::Cast(y)) => x.python_eq(py, y),
            (Self::Between(x), Self::Between(y)) => x.python_eq(py, y),
            (Self::Trim(x), Self::Trim(y)) => x.python_eq(py, y),
            (Self::Case(x), Self::Case(y)) => x.python_eq(py, y),
            (Self::Like(x), Self::Like(y)) => x.python_eq(py, y),
            (Self::Custom(x), Self::Custom(y)) => x.python_eq(py, y),
            _ => Ok(false),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Expr(std::sync::Arc<ExprData>);

impl Expr {
    #[inline(always)]
    pub fn new(val: impl Into<ExprData>) -> Self {
        Self(std::sync::Arc::new(val.into()))
    }

    #[inline(always)]
    pub fn unwrap_or_clone(this: Self) -> ExprData {
        std::sync::Arc::unwrap_or_clone(this.0)
    }
}

impl From<ExprData> for Expr {
    #[inline(always)]
    fn from(value: ExprData) -> Self {
        Self::new(value)
    }
}

impl AsRef<ExprData> for Expr {
    fn as_ref(&self) -> &ExprData {
        self.0.as_ref()
    }
}

impl std::ops::Deref for Expr {
    type Target = ExprData;

    fn deref(&self) -> &Self::Target {
        self.0.as_ref()
    }
}

macro_rules! derive_from {
    ($($variant:ident($from:ty),)+) => {
        $(
            impl From<$from> for ExprData {
                fn from(value: $from) -> Self {
                    Self::$variant(value)
                }
            }
        )+
    };
}

derive_from!(
    Ident(Ident),
    Value(Value),
    Tuple(Tuple),
    Unary(Unary),
    Binary(Binary),
    Function(Function),
    IsEqual(IsEqual),
    IsDistinctFrom(IsDistinctFrom),
    IsIn(IsIn),
    Cast(Cast),
    Between(Between),
    Trim(Trim),
    Case(Case),
    Like(Like),
    Custom(Custom),
);
