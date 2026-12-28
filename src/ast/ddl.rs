//! Data Definition Language (DDL) AST definitions.

use super::data_type;
use super::expr;

/// Compares two [`Option<expr::Expr>`] using Expr::python_eq method
fn option_expr_eq(
    py: pyo3::Python<'_>,
    a: Option<&expr::Expr>,
    b: Option<&expr::Expr>,
) -> pyo3::PyResult<bool> {
    match (a, b) {
        (Some(a), Some(b)) => a.python_eq(py, b),
        (None, None) => Ok(true),
        _ => Ok(false),
    }
}

/// Represents `CASCADE` and `RESTRICT` keywords in `DROP` statements.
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

/// Represents a `DROP TABLE` statement.
///
/// ```ignore
/// DROP TABLE [IF EXISTS] <name>
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DropTable {
    /// Table name.
    pub name: expr::Ident,

    /// Emits `IF EXISTS`.
    pub if_exists: bool,

    /// Optional `CASCADE` or `RESTRICT` behavior.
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

impl IndexColumn {
    /// Performs Python `==`.
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.order != other.order {
            return Ok(false);
        }
        self.column.python_eq(py, &other.column)
    }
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

impl CreateIndex {
    /// Performs Python `==`.
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.name != other.name
            || self.unique != other.unique
            || self.if_not_exists != other.if_not_exists
            || self.table_name != other.table_name
            || self.include != other.include
            || self.index_type != other.index_type
            || self.columns.len() != other.columns.len()
        {
            return Ok(false);
        }

        if !option_expr_eq(py, self.predicate.as_ref(), other.predicate.as_ref())? {
            return Ok(false);
        }

        for (a, b) in self.columns.iter().zip(other.columns.iter()) {
            if !a.python_eq(py, b)? {
                return Ok(false);
            }
        }

        Ok(true)
    }
}

/// Represents a `DROP INDEX` statement.
///
/// ```ignore
/// DROP INDEX [IF EXISTS] <name> [ON <table>] [CASCADE | RESTRICT]
/// DROP INDEX [IF EXISTS] <table>.<name> [CASCADE | RESTRICT]
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DropIndex {
    /// Index name. One identifier.
    pub name: arcstr::ArcStr,

    /// Table name. Used on dialects requiring `ON <table>` or `<table>.<name>`, ignored elsewhere.
    pub table_name: expr::Ident,

    /// `IF EXISTS`.
    pub if_exists: bool,

    /// `CASCADE` or `RESTRICT`.
    pub behavior: Option<DropBehavior>,
}

/// Represents an `ALTER INDEX ... RENAME` statement.
///
/// ```ignore
/// ALTER INDEX <name> RENAME TO <to_name>
/// ALTER TABLE <table_name> RENAME INDEX <name> TO <to_name>
/// EXEC sp_rename '<table_name>.<name>', '<to_name>', 'INDEX'
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AlterIndexRename {
    /// Existing index name.
    pub name: arcstr::ArcStr,
    /// Target table identifier.
    pub table_name: expr::Ident,
    /// New index name.
    pub to_name: arcstr::ArcStr,
}

/// Represents an `ALTER INDEX ... REBUILD` or `REINDEX INDEX` statement.
///
/// ```ignore
/// REINDEX INDEX [CONCURRENTLY] <name>
/// ALTER INDEX <name> REBUILD [ONLINE]
/// ALTER INDEX <name> ON <table_name> REBUILD [WITH (ONLINE = ON)]
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AlterIndexRebuild {
    /// Index name.
    pub name: arcstr::ArcStr,
    /// Target table identifier.
    pub table_name: expr::Ident,
    /// Rebuild online / concurrently when supported (`CONCURRENTLY`, `ONLINE`, `WITH (ONLINE = ON)`).
    pub online: bool,
}

/// Represents an `ALTER INDEX` statement.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AlterIndex {
    /// Rename an index.
    Rename(AlterIndexRename),
    /// Rebuild/defragment an index.
    Rebuild(AlterIndexRebuild),
}

impl AlterIndex {
    /// Existing index name.
    #[inline]
    pub fn name(&self) -> &arcstr::ArcStr {
        match self {
            Self::Rename(c) => &c.name,
            Self::Rebuild(c) => &c.name,
        }
    }

    /// Target table identifier.
    #[inline]
    pub fn table_name(&self) -> &expr::Ident {
        match self {
            Self::Rename(c) => &c.table_name,
            Self::Rebuild(c) => &c.table_name,
        }
    }
}

/// Generated column storage mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, strum::EnumString, strum::IntoStaticStr)]
#[strum(ascii_case_insensitive)]
pub enum ColumnGeneratedType {
    /// Emits `VIRTUAL`.
    #[strum(serialize = "VIRTUAL")]
    Virtual,
    /// Emits `STORED`.
    #[strum(serialize = "STORED")]
    Stored,
}

/// Represents `GENERATED ALWAYS AS (<expression>) [VIRTUAL | PERSISTED | STORED]`.
#[derive(Debug, Clone)]
pub struct ColumnGenerated {
    /// Generated expression.
    pub expression: expr::Expr,
    /// Optional storage kind.
    pub generated_type: Option<ColumnGeneratedType>,
}

impl ColumnGenerated {
    /// Performs Python `==`.
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.generated_type != other.generated_type {
            return Ok(false);
        }
        self.expression.python_eq(py, &other.expression)
    }
}

/// Column definition.
///
/// ```ignore
/// <name> <data_type> [GENERATED ALWAYS AS (<expression>) [VIRTUAL | STORED | PERSISTED]]
/// [PRIMARY KEY | UNIQUE] [<auto_increment>] {NULL | NOT NULL} [DEFAULT <default>] [CHECK (<check>)]
/// [COMMENT <comment>] [<extra>]
/// ```
#[derive(Debug, Clone)]
pub struct Column {
    /// Column name.
    pub name: arcstr::ArcStr,

    /// Column data type.
    pub data_type: data_type::DataType,

    /// Emit `PRIMARY KEY` keyword.
    pub primary_key: bool,

    /// Emit `UNIQUE` keyword.
    pub unique: bool,

    /// Whether the column is nullable.
    pub nullable: bool,

    /// Default value expression.
    pub default: Option<expr::Expr>,

    /// Column-level `CHECK` constraint expression.
    pub check: Option<expr::Expr>,

    /// Extra raw SQL appended at the end.
    pub extra: Option<arcstr::ArcStr>,

    /// Column comment (emitted on dialects supporting inline column comments).
    pub comment: Option<arcstr::ArcStr>,

    /// Whether the column is auto-increment / identity.
    pub auto_increment: bool,

    /// `GENERATED ALWAYS AS` specification.
    pub generated: Option<ColumnGenerated>,
}

impl Column {
    /// Performs Python `==`.
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.name != other.name
            || self.data_type != other.data_type
            || self.primary_key != other.primary_key
            || self.unique != other.unique
            || self.nullable != other.nullable
            || self.extra != other.extra
            || self.comment != other.comment
            || self.auto_increment != other.auto_increment
        {
            return Ok(false);
        }

        if !option_expr_eq(py, self.default.as_ref(), other.default.as_ref())? {
            return Ok(false);
        }
        if !option_expr_eq(py, self.check.as_ref(), other.check.as_ref())? {
            return Ok(false);
        }

        match (&self.generated, &other.generated) {
            (Some(a), Some(b)) => a.python_eq(py, b),
            (None, None) => Ok(true),
            _ => Ok(false),
        }
    }
}

/// Action written after `ON DELETE` or `ON UPDATE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, strum::EnumString, strum::IntoStaticStr)]
#[strum(ascii_case_insensitive)]
pub enum ReferentialAction {
    /// Emits `RESTRICT`.
    #[strum(serialize = "RESTRICT")]
    Restrict,
    /// Emits `CASCADE`.
    #[strum(serialize = "CASCADE")]
    Cascade,
    /// Emits `SET NULL`.
    #[strum(serialize = "SET NULL")]
    SetNull,
    /// Emits `NO ACTION`.
    #[strum(serialize = "NO ACTION")]
    NoAction,
    /// Emits `SET DEFAULT`.
    #[strum(serialize = "SET DEFAULT")]
    SetDefault,
}

/// `UNIQUE` table constraint.
///
/// ```ignore
/// [CONSTRAINT <name>] UNIQUE (<column>, ...)
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UniqueConstraint {
    /// Optional constraint name.
    pub name: Option<arcstr::ArcStr>,
    /// Constrained columns. At least one.
    pub columns: Vec<arcstr::ArcStr>,
}

/// `PRIMARY KEY` table constraint.
///
/// ```ignore
/// [CONSTRAINT <name>] PRIMARY KEY (<column>, ...)
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PrimaryKeyConstraint {
    /// Optional constraint name.
    pub name: Option<arcstr::ArcStr>,
    /// Constrained columns. At least one.
    pub columns: Vec<arcstr::ArcStr>,
}

/// `FOREIGN KEY` table constraint.
///
/// ```ignore
/// [CONSTRAINT <name>] FOREIGN KEY (<column>, ...) REFERENCES <table> (<column>, ...)
/// [ON DELETE <action>] [ON UPDATE <action>]
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ForeignKeyConstraint {
    /// Optional constraint name.
    pub name: Option<arcstr::ArcStr>,
    /// Constrained columns. At least one.
    pub columns: Vec<arcstr::ArcStr>,
    /// Referenced table.
    pub references: expr::Ident,
    /// Referenced columns. At least one.
    pub ref_columns: Vec<arcstr::ArcStr>,
    /// `ON DELETE` action.
    pub on_delete: Option<ReferentialAction>,
    /// `ON UPDATE` action.
    pub on_update: Option<ReferentialAction>,
}

/// `CHECK` table constraint.
///
/// ```ignore
/// [CONSTRAINT <name>] CHECK (<expression>)
/// ```
#[derive(Debug, Clone)]
pub struct CheckConstraint {
    /// Optional constraint name.
    pub name: Option<arcstr::ArcStr>,
    /// Predicate inside `CHECK (...)`.
    pub expression: expr::Expr,
}

impl CheckConstraint {
    /// Performs Python `==`.
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.name != other.name {
            return Ok(false);
        }
        self.expression.python_eq(py, &other.expression)
    }
}

/// Table-level constraint AST.
#[derive(Debug, Clone)]
pub enum Constraint {
    /// `UNIQUE` constraint.
    Unique(UniqueConstraint),
    /// `PRIMARY KEY` constraint.
    PrimaryKey(PrimaryKeyConstraint),
    /// `FOREIGN KEY` constraint.
    ForeignKey(ForeignKeyConstraint),
    /// `CHECK` constraint.
    Check(CheckConstraint),
}

impl Constraint {
    /// Optional constraint name.
    #[inline]
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::Unique(c) => c.name.as_deref(),
            Self::PrimaryKey(c) => c.name.as_deref(),
            Self::ForeignKey(c) => c.name.as_deref(),
            Self::Check(c) => c.name.as_deref(),
        }
    }

    /// Performs Python `==`.
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        match (self, other) {
            (Self::Unique(a), Self::Unique(b)) => Ok(a == b),
            (Self::PrimaryKey(a), Self::PrimaryKey(b)) => Ok(a == b),
            (Self::ForeignKey(a), Self::ForeignKey(b)) => Ok(a == b),
            (Self::Check(a), Self::Check(b)) => a.python_eq(py, b),
            _ => Ok(false),
        }
    }
}

impl AsRef<Self> for Constraint {
    #[inline(always)]
    fn as_ref(&self) -> &Self {
        self
    }
}

/// Represents a `CREATE TABLE` statement.
///
/// ```ignore
/// CREATE [TEMPORARY | PRIVATE TEMPORARY] TABLE [IF NOT EXISTS] <name> (...)
/// ```
#[derive(Debug, Clone)]
pub struct CreateTable {
    /// Table name.
    pub name: expr::Ident,

    /// Column definitions. At least one.
    pub columns: Vec<Column>,

    /// Table-level constraints, written after the columns.
    pub constraints: Vec<Constraint>,

    /// Emits `IF NOT EXISTS`.
    pub if_not_exists: bool,

    /// Session-private temporary table. The keyword comes from the dialect.
    pub temporary: bool,

    /// Table comment.
    pub comment: Option<arcstr::ArcStr>,

    /// Extra raw SQL appended after the other clauses.
    pub extra: Option<arcstr::ArcStr>,
}

impl CreateTable {
    /// Performs Python `==`.
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.name != other.name
            || self.if_not_exists != other.if_not_exists
            || self.temporary != other.temporary
            || self.comment != other.comment
            || self.extra != other.extra
            || self.columns.len() != other.columns.len()
            || self.constraints.len() != other.constraints.len()
        {
            return Ok(false);
        }

        for (a, b) in self.columns.iter().zip(other.columns.iter()) {
            if !a.python_eq(py, b)? {
                return Ok(false);
            }
        }

        for (a, b) in self.constraints.iter().zip(other.constraints.iter()) {
            if !a.python_eq(py, b)? {
                return Ok(false);
            }
        }

        Ok(true)
    }
}

/// Represents a `ALTER TABLE ... ADD COLUMN` statement.
///
/// ```ignore
/// ALTER TABLE <table_name> ADD COLUMN <column>
/// ```
#[derive(Debug, Clone)]
pub struct AlterTableAddColumn {
    /// Table name
    pub table_name: expr::Ident,
    /// Column definition, boxed to reduce memory size
    pub column: Box<Column>,
}

impl AlterTableAddColumn {
    /// Performs Python `==`.
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.table_name != other.table_name {
            return Ok(false);
        }
        self.column.python_eq(py, &other.column)
    }
}

/// Represents a `ALTER TABLE ... DROP COLUMN` statement.
///
/// ```ignore
/// ALTER TABLE <table_name> DROP COLUMN <name>
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AlterTableDropColumn {
    /// Table name
    pub table_name: expr::Ident,
    /// Column name to drop
    pub name: arcstr::ArcStr,
}

/// Represents a `ALTER TABLE ... RENAME TO` statement.
///
/// ```ignore
/// ALTER TABLE <table_name> RENAME TO <name>
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AlterTableRenameTable {
    /// Table name
    pub table_name: expr::Ident,
    /// The new name
    pub name: arcstr::ArcStr,
}

/// Represents a `ALTER TABLE ... RENAME COLUMN` statement.
///
/// ```ignore
/// ALTER TABLE <table_name> RENAME COLUMN <from_name> to <to_name>
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AlterTableRenameColumn {
    /// Table name
    pub table_name: expr::Ident,
    /// The column name we want to change
    pub from_name: arcstr::ArcStr,
    /// The new name for column
    pub to_name: arcstr::ArcStr,
}

/// Represents a `ALTER TABLE ... ADD CONSTRAINT` statement.
///
/// ```ignore
/// ALTER TABLE <table_name> ADD CONSTRAINT <constraint>
/// ```
#[derive(Debug, Clone)]
pub struct AlterTableAddConstraint {
    /// Table name
    pub table_name: expr::Ident,
    /// Constraint definition, boxed to reduce memory size
    pub constraint: Box<Constraint>,
}

impl AlterTableAddConstraint {
    /// Performs Python `==`.
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        if self.table_name != other.table_name {
            return Ok(false);
        }
        self.constraint.python_eq(py, &other.constraint)
    }
}

/// Represents a `ALTER TABLE ... DROP CONSTRAINT` statement.
///
/// ```ignore
/// ALTER TABLE <table_name> DROP CONSTRAINT <name>
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AlterTableDropConstraint {
    /// Table name
    pub table_name: expr::Ident,
    /// The constraint we want to drop
    pub name: arcstr::ArcStr,
}

/// Represents a `ALTER TABLE` statement.
#[derive(Debug, Clone)]
pub enum AlterTable {
    /// `ALTER TABLE ... ADD COLUMN`.
    AddColumn(AlterTableAddColumn),
    /// `ALTER TABLE ... DROP COLUMN`.
    DropColumn(AlterTableDropColumn),
    /// `ALTER TABLE ... RENAME COLUMN`.
    RenameColumn(AlterTableRenameColumn),
    /// `ALTER TABLE ... RENAME TO`.
    RenameTable(AlterTableRenameTable),
    /// `ALTER TABLE ... ADD CONSTRAINT`.
    AddConstraint(AlterTableAddConstraint),
    /// `ALTER TABLE ... DROP CONSTRAINT`.
    DropConstraint(AlterTableDropConstraint),
}

impl AlterTable {
    /// Target table identifier.
    #[inline]
    pub fn table_name(&self) -> &expr::Ident {
        match self {
            Self::AddColumn(c) => &c.table_name,
            Self::DropColumn(c) => &c.table_name,
            Self::RenameColumn(c) => &c.table_name,
            Self::RenameTable(c) => &c.table_name,
            Self::AddConstraint(c) => &c.table_name,
            Self::DropConstraint(c) => &c.table_name,
        }
    }

    /// Performs Python `==`.
    pub fn python_eq(&self, py: pyo3::Python<'_>, other: &Self) -> pyo3::PyResult<bool> {
        match (self, other) {
            (Self::AddColumn(a), Self::AddColumn(b)) => a.python_eq(py, b),
            (Self::DropColumn(a), Self::DropColumn(b)) => Ok(a == b),
            (Self::RenameColumn(a), Self::RenameColumn(b)) => Ok(a == b),
            (Self::RenameTable(a), Self::RenameTable(b)) => Ok(a == b),
            (Self::AddConstraint(a), Self::AddConstraint(b)) => a.python_eq(py, b),
            (Self::DropConstraint(a), Self::DropConstraint(b)) => Ok(a == b),
            _ => Ok(false),
        }
    }
}

/// `CREATE TYPE` data type
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CreateTypeDataType {
    /// A simple/collection data type
    Type(data_type::DataType),
    /// Enum data type
    Enum(Vec<arcstr::ArcStr>),
    /// Struct data type
    Struct(Vec<(arcstr::ArcStr, data_type::DataType)>),
}

/// Represents a `CREATE TYPE` statement.
///
/// ```ignore
/// CREATE TYPE <name> AS <data_type>
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CreateType {
    /// Type name
    pub name: expr::Ident,
    /// Data type, which can be a data type, enum, or struct
    pub data_type: CreateTypeDataType,
}

/// Kind of user-defined type targeted by `DROP TYPE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, strum::EnumString, strum::IntoStaticStr)]
#[strum(ascii_case_insensitive)]
pub enum DropTypeDataType {
    /// Scalar/collection type (`CREATE DOMAIN` on PostgreSQL/Oracle, `CREATE TYPE` on DuckDB/MsSQL).
    #[strum(serialize = "TYPE")]
    Type,
    /// Enum type (`CREATE DOMAIN` on Oracle, `CREATE TYPE` on PostgreSQL/DuckDB).
    #[strum(serialize = "ENUM")]
    Enum,
    /// Composite/struct type (`CREATE TYPE` on PostgreSQL/Oracle/DuckDB).
    #[strum(serialize = "STRUCT")]
    Struct,
}

/// Represents a `DROP TYPE` statement.
///
/// ```ignore
/// DROP {TYPE | DOMAIN} [IF EXISTS] <name> [CASCADE | RESTRICT | FORCE];
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DropType {
    /// Type name
    pub name: expr::Ident,
    /// Target kind (`TYPE`, `ENUM`, `STRUCT`) to pick `DROP DOMAIN` vs `DROP TYPE`
    pub kind: DropTypeDataType,
    /// Emits `IF EXISTS`
    pub if_exists: bool,
    /// `CASCADE` (or `FORCE` on Oracle) or `RESTRICT` behavior
    pub behavior: Option<DropBehavior>,
}

/// Represents a `CREATE SEQUENCE` statement.
///
/// ```ignore
/// CREATE SEQUENCE [IF NOT EXISTS] <name>
///     [START WITH <start_with>]
///     [INCREMENT BY <increment_by>]
///     [MINVALUE <min_value>]
///     [MAXVALUE <max_value>]
///     [ CYCLE | NO CYCLE ]
///     [<extra>]
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CreateSequence {
    /// Sequence name
    pub name: expr::Ident,
    /// Emits `IF NOT EXISTS`
    pub if_not_exists: bool,
    /// Allows the sequence to begin anywhere.
    pub start_with: Option<i64>,
    /// Value added to the current sequence value to create a new value.
    pub increment_by: Option<i64>,
    /// Determines the minimum value a sequence can generate.
    pub min_value: Option<i64>,
    /// Determines the maximum value a sequence can generate.
    pub max_value: Option<i64>,
    /// Allows the sequence to wrap around when the
    /// maxvalue or minvalue has been reached by an ascending or descending
    /// sequence respectively. If the limit is reached, the next number generated
    /// will be the minvalue or maxvalue, respectively.
    pub cycle: Option<bool>,
    /// Extra raw SQL appended after the other clauses.
    pub extra: Option<arcstr::ArcStr>,
}

/// Represents an `ALTER SEQUENCE` statement.
///
/// ```ignore
/// ALTER SEQUENCE [IF EXISTS] <name>
///     [INCREMENT BY <increment_by>]
///     [MINVALUE <min_value>]
///     [MAXVALUE <max_value>]
///     [CYCLE | NO CYCLE]
///     [RESTART WITH <start_with>]
///     [<extra>]
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AlterSequence {
    /// Sequence name
    pub name: expr::Ident,
    /// Emits `IF EXISTS`
    pub if_exists: bool,
    /// Value used in `RESTART [START] WITH <n>`
    pub start_with: Option<i64>,
    /// Value added to the current sequence value to create a new value.
    pub increment_by: Option<i64>,
    /// Determines the minimum value a sequence can generate.
    pub min_value: Option<i64>,
    /// Determines the maximum value a sequence can generate.
    pub max_value: Option<i64>,
    /// Allows the sequence to wrap around when `min_value` or `max_value` is reached.
    pub cycle: Option<bool>,
    /// Extra raw SQL appended after the other clauses.
    pub extra: Option<arcstr::ArcStr>,
}

/// Represents a `DROP SEQUENCE` statement.
///
/// ```ignore
/// DROP SEQUENCE [IF EXISTS] <name>;
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DropSequence {
    /// Sequence name
    pub name: expr::Ident,
    /// Emits `IF EXISTS`
    pub if_exists: bool,
}

/// Represents an `ALTER TYPE ... RENAME TO` statement.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AlterTypeRename {
    /// Existing type name.
    pub name: expr::Ident,
    /// New type name.
    pub to_name: arcstr::ArcStr,
}

/// Represents an `ALTER TYPE ... ADD VALUE` statement.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AlterTypeAddValue {
    /// Enum type name.
    pub name: expr::Ident,
    /// Value to add.
    pub value: arcstr::ArcStr,
    /// Optional value placement.
    pub position: Option<AlterTypeValuePosition>,
}

/// Represents an `ALTER TYPE ... RENAME VALUE` statement.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AlterTypeRenameValue {
    /// Enum type name.
    pub name: expr::Ident,
    /// Existing enum value.
    pub old_value: arcstr::ArcStr,
    /// New enum value.
    pub new_value: arcstr::ArcStr,
}

/// Position of a new enum value.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AlterTypeValuePosition {
    /// Add the value before another value.
    Before(arcstr::ArcStr),
    /// Add the value after another value.
    After(arcstr::ArcStr),
}

/// Represents an `ALTER TYPE` statement.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AlterType {
    /// Rename a type.
    Rename(AlterTypeRename),
    /// Add an enum value.
    AddValue(AlterTypeAddValue),
    /// Rename an enum value.
    RenameValue(AlterTypeRenameValue),
}

impl AlterType {
    /// Type name targeted by this statement.
    #[inline]
    pub fn name(&self) -> &expr::Ident {
        match self {
            Self::Rename(c) => &c.name,
            Self::AddValue(c) => &c.name,
            Self::RenameValue(c) => &c.name,
        }
    }
}
