use super::expr;

/// Represents `CASCADE` and `RESTRICT` keywords in `DROP SCHEMA` statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, strum::EnumString, strum::IntoStaticStr)]
#[strum(ascii_case_insensitive)]
pub enum DropBehavior {
    /// Emits `CASCADE`.
    #[strum(serialize = "CASCADE")]
    Cascade,
    /// Emits `RESTRICT`.
    #[strum(serialize = "RESTRICT")]
    Restrict,
}

/// Represents `ASC` and `DESC` keywords.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, strum::EnumString, strum::IntoStaticStr)]
#[strum(ascii_case_insensitive)]
pub enum Order {
    /// Emits `ASC`.
    #[strum(serialize = "ASC")]
    Asc,
    /// Emits `DESC`.
    #[strum(serialize = "DESC")]
    Desc,
}

/// Represent a `CREATE SCHEMA` statement.
///
/// ```ignore
/// CREATE SCHEMA [IF NOT EXISTS] <name> [AUTHORIZATION <authorization>]
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CreateSchema {
    /// Schema name e.g. `"datasets"`
    pub name: arcstr::ArcStr,

    /// Emits `IF NOT EXISTS`.
    pub if_not_exists: bool,

    /// Authorization name.
    pub authorization: Option<arcstr::ArcStr>,
}

/// Represent a `DROP SCHEMA` statement.
///
/// ```ignore
/// DROP SCHEMA [IF EXISTS] <name> [CASCADE | RESTRICT]
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DropSchema {
    /// Schema name e.g. `"datasets"`
    pub name: arcstr::ArcStr,

    /// Emits `IF EXISTS`.
    pub if_exists: bool,

    /// `CASCADE` and `RESTRICT` keywords
    pub behavior: Option<DropBehavior>,
}

/// One key of a `CREATE INDEX` column list.
#[derive(Debug, Clone)]
pub struct IndexColumn {
    /// Index column expression.
    pub column: expr::Expr,

    /// Index column order.
    pub order: Order,
}

/// Represents a `CREATE INDEX` statement.
///
/// ```ignore
/// CREATE [UNIQUE] INDEX [IF NOT EXISTS] <name>
/// ON <table>
/// [USING <index_type>]
/// (<column> [ASC | DESC], ...)
/// [USING <index_type>]
/// [INCLUDE (<include>, ...)]
/// [WHERE <predicate>]
/// ```
#[derive(Debug, Clone)]
pub struct CreateIndex {
    /// Index name, a single identifier such as `"idx_users_user_id"`.
    pub name: arcstr::ArcStr,

    /// `CREATE UNIQUE INDEX` when set.
    pub unique: bool,

    /// `IF NOT EXISTS`.
    pub if_not_exists: bool,

    /// Table name.
    pub table_name: expr::Ident,

    /// Index columns. At least one.
    pub columns: Vec<IndexColumn>,

    /// Partial index predicate (`WHERE`).
    pub predicate: Option<expr::Expr>,

    /// Included columns (`INCLUDE`). Each entry is one identifier.
    pub include: Vec<arcstr::ArcStr>,

    /// Index access method, written unchanged after `USING`.
    ///
    /// Placement depends on the dialect: before the column list, or after it.
    pub index_type: Option<arcstr::ArcStr>,
}
