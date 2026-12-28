import typing

from _typeshed import Self

from .dialects import Dialect
from .expr import Expr, Ident, _IntoDataType, _IntoExprIdent, _IntoExprLiteral, _IntoIdent

class DataDefinitionLanguage:
    """Base of every DDL statement. Construct a subclass, not this class.

    Examples:
        >>> from rapidquery.ddl import CreateSchema
        >>> from rapidquery.dialects import PostgreSQL
        >>> CreateSchema("app").to_sql(PostgreSQL())
        'CREATE SCHEMA "app"'
    """

    def to_sql(self, dialect: Dialect) -> str:
        """Render this statement with values written as SQL literals.

        Args:
            dialect: Dialect that chooses quoting and literal spelling.

        Returns:
            The SQL text.

        Raises:
            rapidquery.exceptions.WriteSQLError: The dialect cannot render this construct.
            rapidquery.exceptions.SerializeError: A `Value` expression failed to serialize its value
                into SQL literal.
            ValueError: A `CustomExpr` template has a different number of `{}`
                slots than arguments.
        """

@typing.final
class CreateSchema(DataDefinitionLanguage):
    """``CREATE SCHEMA`` statement.

    If the dialect sets ``OPT_SCHEMA_FEATURES_IS_DATABASE``, ``to_sql`` writes
    ``CREATE DATABASE`` instead.

    Examples:
        >>> from rapidquery.ddl import CreateSchema
        >>> from rapidquery.dialect import PostgreSql
        >>> CreateSchema("app").to_sql(PostgreSql)
        'CREATE SCHEMA "app"'
    """

    def __new__(
        cls: type[Self],
        name: str,
        *,
        if_not_exists: bool = False,
        authorization: str | None = None,
    ) -> Self:
        """Construct a ``CREATE SCHEMA`` statement.

        If the dialect sets ``OPT_SCHEMA_FEATURES_IS_DATABASE``, this writes
        ``CREATE DATABASE`` instead.

        Arguments:
            name: Schema name, such as ``"analysis"``. A multipart name such as
                ``"public"."analysis"`` is allowed.

            if_not_exists: Write ``IF NOT EXISTS``. If a dialect does not support this
                capability, RapidQuery modifies the statement and adapts it to the dialect.

                Note: If you want to use this feature in MsSQL, the `EXEC` function must exist.

            authorization: Write ``AUTHORIZATION name``. The clause names the
                owner of the new schema.
        """
        ...

    @property
    def name(self) -> str:
        """Schema name."""

    @property
    def if_not_exists(self) -> bool:
        """Whether the statement writes ``IF NOT EXISTS``."""

    @property
    def authorization(self) -> str | None:
        """Owner name, or ``None``."""

class AlterType(DataDefinitionLanguage):
    """Base class for ALTER TYPE statements. Construct a subclass, not this class."""

    @property
    def name(self) -> Ident:
        """Target type identifier."""


@typing.final
class AlterTypeRename(AlterType):
    """Rename a user-defined type."""

    def __new__(
        cls: type[Self],
        name: _IntoIdent,
        to_name: str,
    ) -> Self:
        """Construct an ALTER TYPE RENAME statement."""
        ...

    @property
    def to_name(self) -> str:
        """New type name."""


@typing.final
class AlterTypeAddValue(AlterType):
    """Add a value to an enum type."""

    def __new__(
        cls: type[Self],
        name: _IntoIdent,
        value: str,
        *,
        position: tuple[typing.Literal["BEFORE", "AFTER"], str] | None = None,
    ) -> Self:
        """Construct an ALTER TYPE ADD VALUE statement."""
        ...

    @property
    def value(self) -> str:
        """Enum value to add."""

    @property
    def position(
        self,
    ) -> tuple[typing.Literal["BEFORE", "AFTER"], str] | None:
        """Optional position relative to an existing enum value."""


@typing.final
class AlterTypeRenameValue(AlterType):
    """Rename an existing enum value."""

    def __new__(
        cls: type[Self],
        name: _IntoIdent,
        old_value: str,
        new_value: str,
    ) -> Self:
        """Construct an ALTER TYPE RENAME VALUE statement."""
        ...

    @property
    def old_value(self) -> str:
        """Existing enum value."""

    @property
    def new_value(self) -> str:
        """Replacement enum value."""


@typing.final
class DropSchema(DataDefinitionLanguage):
    """``DROP SCHEMA`` statement.

    Examples:
        >>> from rapidquery.ddl import DropSchema
        >>> from rapidquery.dialects import PostgreSQL
        >>> DropSchema("app").to_sql(PostgreSQL())
        'DROP SCHEMA "app"'
    """

    def __new__(
        cls: type[Self],
        name: str,
        *,
        if_exists: bool = False,
        behavior: typing.Literal["CASCADE", "RESTRICT"] | str | None = None,
    ) -> Self:
        """Construct a ``DROP SCHEMA`` statement.

        Args:
            name: Schema name, such as ``"analysis"``. A multipart name is
                allowed.
            if_exists: Write ``IF EXISTS``.
            behavior: Write ``CASCADE`` or ``RESTRICT``.
        """
        ...

    @property
    def name(self) -> str:
        """Schema name."""

    @property
    def if_exists(self) -> bool:
        """Whether the statement writes ``IF EXISTS``."""

    @property
    def behavior(self) -> typing.Literal["CASCADE", "RESTRICT"] | None:
        """``CASCADE``, ``RESTRICT``, or ``None``."""

@typing.final
class DropTable(DataDefinitionLanguage):
    """``DROP TABLE`` statement.

    Examples:
        >>> from rapidquery.ddl import DropTable
        >>> from rapidquery.dialects import PostgreSQL
        >>> DropTable("users").to_sql(PostgreSQL())
        'DROP TABLE "users"'
    """

    def __new__(
        cls: type[Self],
        name: _IntoExprIdent,
        *,
        if_exists: bool = False,
        behavior: typing.Literal["CASCADE", "RESTRICT"] | str | None = None,
    ) -> Self:
        """Construct a ``DROP TABLE`` statement.

        Args:
            name: Table name. A multipart name is allowed.
            if_exists: Write ``IF EXISTS``.
            behavior: Write ``CASCADE`` or ``RESTRICT`` when supported by the dialect.
        """
        ...

    @property
    def name(self) -> Expr:
        """Table identifier."""

    @property
    def if_exists(self) -> bool:
        """Whether the statement writes ``IF EXISTS``."""

    @property
    def behavior(self) -> typing.Literal["CASCADE", "RESTRICT"] | None:
        """``CASCADE``, ``RESTRICT``, or ``None``."""

@typing.final
class IndexColumn:
    """One key in a ``CREATE INDEX`` column list.

    Examples:
        >>> from rapidquery.ddl import IndexColumn
        >>> IndexColumn("created_at", order="DESC")
        IndexColumn(Ident("created_at"), order="DESC")
    """

    def __new__(
        cls: type[Self],
        column: _IntoExprIdent,
        *,
        order: typing.Literal["ASC", "DESC"] | str | None = None,
    ) -> Self:
        """Construct an index key specification.

        Args:
            column: Column name (bare ``str`` becomes ``Ident``) or expression.
            order: Sort direction (``"ASC"`` or ``"DESC"``). Defaults to ``"ASC"``.
        """
        ...

    @property
    def column(self) -> Expr:
        """Index column expression."""

    @property
    def order(self) -> typing.Literal["ASC", "DESC"]:
        """Sort direction (``"ASC"`` or ``"DESC"``)."""

@typing.final
class CreateIndex(DataDefinitionLanguage):
    """``CREATE INDEX`` statement.

    Examples:
        >>> from rapidquery.ddl import CreateIndex
        >>> from rapidquery.dialects import PostgreSQL
        >>> CreateIndex("idx_users_email", "users", ["email"], unique=True).to_sql(PostgreSQL())
        'CREATE UNIQUE INDEX "idx_users_email" ON "users" ("email" ASC)'
    """

    def __new__(
        cls: type[Self],
        name: str,
        table_name: _IntoIdent,
        columns: typing.Sequence[_IntoExprIdent],
        *,
        unique: bool = False,
        if_not_exists: bool = False,
        include: typing.Sequence[str] | None = None,
        predicate: Expr | None = None,
        index_type: str | None = None,
    ) -> Self:
        """Construct a ``CREATE INDEX`` statement.

        Args:
            name: Index name.
            table_name: Target table identifier.
            columns: Non-empty sequence of index columns or expressions.
            unique: Emit ``CREATE UNIQUE INDEX``.
            if_not_exists: Emit ``IF NOT EXISTS`` (raises ``WriteSQLError`` if unsupported).
            include: Optional ``INCLUDE (...)`` column names.
            predicate: Optional ``WHERE`` predicate for partial indexes.
            index_type: Optional ``USING <index_type>`` access method.
        """
        ...

    @property
    def name(self) -> str:
        """Index name."""

    @property
    def unique(self) -> bool:
        """Whether ``UNIQUE`` is set."""

    @property
    def if_not_exists(self) -> bool:
        """Whether ``IF NOT EXISTS`` is set."""

    @property
    def table_name(self) -> Ident:
        """Target table identifier."""

    @property
    def columns(self) -> tuple[IndexColumn, ...]:
        """Index column specifications."""

    @property
    def predicate(self) -> Expr | None:
        """Partial index predicate, or ``None``."""

    @property
    def include(self) -> list[str]:
        """Included column names."""

    @property
    def index_type(self) -> str | None:
        """Index access method, or ``None``."""

@typing.final
class DropIndex(DataDefinitionLanguage):
    """``DROP INDEX`` statement.

    Examples:
        >>> from rapidquery.ddl import DropIndex
        >>> from rapidquery.dialects import PostgreSQL
        >>> DropIndex("idx_users_email", "users", if_exists=True).to_sql(PostgreSQL())
        'DROP INDEX IF EXISTS "idx_users_email"'
    """

    def __new__(
        cls: type[Self],
        name: str,
        table_name: _IntoIdent,
        *,
        if_exists: bool = False,
        behavior: typing.Literal["CASCADE", "RESTRICT"] | str | None = None,
    ) -> Self:
        """Construct a ``DROP INDEX`` statement.

        Args:
            name: Index name.
            table_name: Target table identifier. Emitted on dialects requiring
                ``ON <table>`` (MySQL, MsSQL) and ignored elsewhere.
            if_exists: Emit ``IF EXISTS``.
            behavior: Emit ``CASCADE`` or ``RESTRICT``.
        """
        ...

    @property
    def name(self) -> str:
        """Index name."""

    @property
    def table_name(self) -> Ident:
        """Target table identifier."""

    @property
    def if_exists(self) -> bool:
        """Whether ``IF EXISTS`` is set."""

    @property
    def behavior(self) -> typing.Literal["CASCADE", "RESTRICT"] | None:
        """``CASCADE``, ``RESTRICT``, or ``None``."""

class AlterIndex(DataDefinitionLanguage):
    """Base class for ``ALTER INDEX`` statements. Construct a subclass, not this class.

    Examples:
        >>> from rapidquery.ddl import AlterIndexRename
        >>> from rapidquery.dialects import PostgreSQL
        >>> AlterIndexRename("idx_old", "users", "idx_new").to_sql(PostgreSQL())
        'ALTER INDEX "idx_old" RENAME TO "idx_new"'
    """

    @property
    def name(self) -> str:
        """Index name."""

    @property
    def table_name(self) -> Ident:
        """Target table identifier."""

@typing.final
class AlterIndexRename(AlterIndex):
    """``ALTER INDEX ... RENAME`` statement.

    Emits ``ALTER INDEX ... RENAME TO ...`` on PostgreSQL and Oracle,
    ``ALTER TABLE ... RENAME INDEX ... TO ...`` on MySQL, and
    ``EXEC sp_rename ..., 'INDEX'`` on MsSQL. Raises ``WriteSQLError`` on
    DuckDB and SQLite.

    Examples:
        >>> from rapidquery.ddl import AlterIndexRename
        >>> from rapidquery.dialects import MySQL
        >>> AlterIndexRename("idx_users_email", "users", "idx_users_email_v2").to_sql(MySQL())
        'ALTER TABLE `users` RENAME INDEX `idx_users_email` TO `idx_users_email_v2`'
    """

    def __new__(
        cls: type[Self],
        name: str,
        table_name: _IntoIdent,
        to_name: str,
    ) -> Self:
        """Construct an ``ALTER INDEX ... RENAME`` statement.

        Args:
            name: Existing index name.
            table_name: Target table identifier.
            to_name: New index name.
        """
        ...

    @property
    def to_name(self) -> str:
        """New index name."""

@typing.final
class AlterIndexRebuild(AlterIndex):
    """``ALTER INDEX ... REBUILD`` / ``REINDEX INDEX`` statement.

    Emits ``REINDEX INDEX [CONCURRENTLY]`` on PostgreSQL,
    ``ALTER INDEX ... REBUILD [ONLINE]`` on Oracle, and
    ``ALTER INDEX ... ON ... REBUILD [WITH (ONLINE = ON)]`` on MsSQL.
    Raises ``WriteSQLError`` on MySQL, DuckDB, and SQLite.

    Examples:
        >>> from rapidquery.ddl import AlterIndexRebuild
        >>> from rapidquery.dialects import Oracle
        >>> AlterIndexRebuild("idx_users_email", "users", online=True).to_sql(Oracle())
        'ALTER INDEX "idx_users_email" REBUILD ONLINE'
    """

    def __new__(
        cls: type[Self],
        name: str,
        table_name: _IntoIdent,
        *,
        online: bool = False,
    ) -> Self:
        """Construct an ``ALTER INDEX ... REBUILD`` statement.

        Args:
            name: Index name.
            table_name: Target table identifier.
            online: Rebuild concurrently/online when supported by the dialect.
        """
        ...

    @property
    def online(self) -> bool:
        """Whether online / concurrent rebuild is enabled."""

@typing.final
class Column:
    """Column definition for ``CREATE TABLE`` / ``ALTER TABLE``.

    Examples:
        >>> from rapidquery.ddl import Column
        >>> from rapidquery.dialects import PostgreSQL
        >>> Column("id", "INTEGER", primary_key=True).to_sql(PostgreSQL())
        '"id" INTEGER PRIMARY KEY NOT NULL'
    """

    def __new__(
        cls: type[Self],
        name: str,
        data_type: _IntoDataType,
        /,
        primary_key: bool = False,
        unique: bool = False,
        nullable: bool | None = None,
        default: _IntoExprLiteral = ...,
        check: _IntoExprLiteral = ...,
        comment: str | None = None,
        auto_increment: bool = False,
        generated: _IntoExprLiteral = ...,
        generated_type: typing.Literal["VIRTUAL", "STORED"] | str | None = None,
        *,
        extra: str | None = None,
    ) -> Self:
        """Construct a column definition.

        Args:
            name: Column name.
            data_type: Column SQL data type (or object implementing ``__data_type__``).
            primary_key: Emit ``PRIMARY KEY``.
            unique: Emit ``UNIQUE`` (ignored when ``primary_key=True``).
            nullable: Whether the column allows ``NULL``. Defaults to
                ``not primary_key and not auto_increment``.
            default: Default value expression.
            check: Column-level ``CHECK`` constraint expression.
            comment: Column comment (emitted on dialects supporting inline comments).
            auto_increment: Emit dialect auto-increment / identity syntax.
            generated: Expression for ``GENERATED ALWAYS AS (...)``.
            generated_type: Optional storage mode.
            extra: Raw SQL appended to the end of the column definition.
        """
        ...

    @property
    def name(self) -> str:
        """Column name."""

    @property
    def data_type(self) -> str:
        """Column data type string."""

    @property
    def primary_key(self) -> bool:
        """Whether ``PRIMARY KEY`` is set."""

    @property
    def unique(self) -> bool:
        """Whether ``UNIQUE`` is set."""

    @property
    def nullable(self) -> bool:
        """Whether the column allows ``NULL``."""

    @property
    def default(self) -> Expr | None:
        """Default value expression, or ``None``."""

    @property
    def check(self) -> Expr | None:
        """Column-level ``CHECK`` expression, or ``None``."""

    @property
    def extra(self) -> str | None:
        """Extra raw SQL, or ``None``."""

    @property
    def comment(self) -> str | None:
        """Column comment, or ``None``."""

    @property
    def auto_increment(self) -> bool:
        """Whether auto-increment / identity is enabled."""

    @property
    def generated(self) -> Expr | None:
        """Generated column expression, or ``None``."""

    @property
    def generated_type(self) -> typing.Literal["VIRTUAL", "STORED"] | None:
        """Generated column storage mode, or ``None``."""

    def to_expr(self) -> Ident:
        """Return an ``Ident`` referencing this column."""

    def to_sql(self, dialect: Dialect) -> str:
        """Render this column definition as raw SQL."""

class Constraint:
    """Base class for table-level constraints. Construct a subclass, not this class."""

    @property
    def name(self) -> str | None:
        """Optional constraint name."""

    def to_sql(self, dialect: Dialect) -> str:
        """
        Render this constraint as raw SQL.

        Note: `Constraint`s are not `DataDefinitionLanguage`, and this method
              generates an incomplete SQL. `Constraint`s are designed for `CreateTable`.
        """

@typing.final
class UniqueConstraint(Constraint):
    """Table-level ``UNIQUE`` constraint."""

    def __new__(cls: type[Self], *columns: str, name: str | None = None) -> Self:
        """Construct a ``UNIQUE`` constraint over one or more columns."""
        ...

    @property
    def columns(self) -> tuple[str, ...]:
        """Constrained column names."""

@typing.final
class PrimaryKeyConstraint(Constraint):
    """Table-level ``PRIMARY KEY`` constraint."""

    def __new__(cls: type[Self], *columns: str, name: str | None = None) -> Self:
        """Construct a ``PRIMARY KEY`` constraint over one or more columns."""
        ...

    @property
    def columns(self) -> tuple[str, ...]:
        """Constrained column names."""

@typing.final
class ForeignKeyConstraint(Constraint):
    """Table-level ``FOREIGN KEY`` constraint."""

    def __new__(
        cls: type[Self],
        columns: typing.Sequence[str],
        references: _IntoIdent,
        ref_columns: typing.Sequence[str],
        *,
        name: str | None = None,
        on_delete: typing.Literal["RESTRICT", "CASCADE", "SET NULL", "NO ACTION", "SET DEFAULT"] | str | None = None,
        on_update: typing.Literal["RESTRICT", "CASCADE", "SET NULL", "NO ACTION", "SET DEFAULT"] | str | None = None,
    ) -> Self:
        """Construct a ``FOREIGN KEY`` constraint."""
        ...

    @property
    def columns(self) -> tuple[str, ...]:
        """Local column names."""

    @property
    def references(self) -> Ident:
        """Referenced table identifier."""

    @property
    def ref_columns(self) -> tuple[str, ...]:
        """Referenced column names."""

    @property
    def on_delete(self) -> typing.Literal["RESTRICT", "CASCADE", "SET NULL", "NO ACTION", "SET DEFAULT"] | None:
        """``ON DELETE`` referential action, or ``None``."""

    @property
    def on_update(self) -> typing.Literal["RESTRICT", "CASCADE", "SET NULL", "NO ACTION", "SET DEFAULT"] | None:
        """``ON UPDATE`` referential action, or ``None``."""

@typing.final
class CheckConstraint(Constraint):
    """Table-level ``CHECK`` constraint."""

    def __new__(cls: type[Self], expression: _IntoExprLiteral, *, name: str | None = None) -> Self:
        """Construct a ``CHECK`` constraint."""
        ...

    @property
    def expression(self) -> Expr:
        """Predicate inside ``CHECK (...)``."""

@typing.final
class CreateTable(DataDefinitionLanguage):
    """``CREATE TABLE`` statement.

    Examples:
        >>> from rapidquery.ddl import Column, CreateTable
        >>> from rapidquery.dialects import PostgreSQL
        >>> CreateTable("users", Column("id", "INTEGER", primary_key=True)).to_sql(PostgreSQL())
        'CREATE TABLE "users" ("id" INTEGER PRIMARY KEY NOT NULL)'
    """

    def __new__(
        cls: type[Self],
        name: _IntoIdent,
        *args: Column | Constraint,
        if_not_exists: bool = False,
        temporary: bool = False,
        comment: str | None = None,
        extra: str | None = None,
    ) -> Self:
        """Construct a ``CREATE TABLE`` statement.

        Args:
            name: Table name identifier.
            *args: Column definitions and table-level constraints (at least one ``Column`` is required).
            if_not_exists: Emit ``IF NOT EXISTS`` (on MsSQL, wraps with ``IF OBJECT_ID(..., 'U') IS NULL BEGIN ...; END;``).
            temporary: Emit dialect temporary table keyword (raises ``WriteSQLError`` if unsupported).
            comment: Table comment (emitted on dialects supporting inline table comments; ignored otherwise).
            extra: Extra raw SQL appended after the other clauses.
        """
        ...

    @property
    def name(self) -> Ident:
        """Table identifier."""

    @property
    def columns(self) -> tuple[Column, ...]:
        """Column definitions."""

    @property
    def constraints(self) -> tuple[Constraint, ...]:
        """Table-level constraints."""

    @property
    def if_not_exists(self) -> bool:
        """Whether ``IF NOT EXISTS`` is enabled."""

    @property
    def temporary(self) -> bool:
        """Whether ``temporary`` is enabled."""

    @property
    def comment(self) -> str | None:
        """Table comment, or ``None``."""

    @property
    def extra(self) -> str | None:
        """Extra raw SQL, or ``None``."""

class AlterTable(DataDefinitionLanguage):
    """Base class for ``ALTER TABLE`` statements. Construct a subclass, not this class.

    Examples:
        >>> from rapidquery.ddl import AlterTableDropColumn
        >>> from rapidquery.dialects import PostgreSQL
        >>> AlterTableDropColumn("users", "legacy_col").to_sql(PostgreSQL())
        'ALTER TABLE "users" DROP COLUMN "legacy_col"'
    """

    @property
    def table_name(self) -> Ident:
        """Target table identifier."""

@typing.final
class AlterTableAddColumn(AlterTable):
    """``ALTER TABLE ... ADD [COLUMN]`` statement.

    Uses ``ADD COLUMN`` on PostgreSQL, DuckDB, SQLite, and MySQL, and ``ADD``
    (without ``COLUMN``) on MsSQL and Oracle.

    Examples:
        >>> from rapidquery.ddl import AlterTableAddColumn, Column
        >>> from rapidquery.dialects import PostgreSQL
        >>> AlterTableAddColumn("users", Column("age", "INTEGER")).to_sql(PostgreSQL())
        'ALTER TABLE "users" ADD COLUMN "age" INTEGER NULL'
    """

    def __new__(cls: type[Self], table_name: _IntoIdent, column: Column) -> Self:
        """Construct an ``ALTER TABLE ... ADD COLUMN`` statement.

        Args:
            table_name: Target table identifier.
            column: Column definition to add.
        """
        ...

    @property
    def column(self) -> Column:
        """Column definition to add."""

@typing.final
class AlterTableDropColumn(AlterTable):
    """``ALTER TABLE ... DROP COLUMN`` statement.

    Examples:
        >>> from rapidquery.ddl import AlterTableDropColumn
        >>> from rapidquery.dialects import PostgreSQL
        >>> AlterTableDropColumn("users", "age").to_sql(PostgreSQL())
        'ALTER TABLE "users" DROP COLUMN "age"'
    """

    def __new__(cls: type[Self], table_name: _IntoIdent, name: str) -> Self:
        """Construct an ``ALTER TABLE ... DROP COLUMN`` statement.

        Args:
            table_name: Target table identifier.
            name: column name to drop.
        """
        ...

    @property
    def name(self) -> str:
        """Column name to drop."""

@typing.final
class AlterTableRenameTable(AlterTable):
    """``ALTER TABLE ... RENAME TO`` statement.

    Uses ``ALTER TABLE ... RENAME TO ...`` on PostgreSQL, DuckDB, SQLite,
    MySQL, and Oracle, and adapts to ``EXEC sp_rename ...`` on MsSQL.

    Examples:
        >>> from rapidquery.ddl import AlterTableRenameTable
        >>> from rapidquery.dialects import PostgreSQL
        >>> AlterTableRenameTable("users", "accounts").to_sql(PostgreSQL())
        'ALTER TABLE "users" RENAME TO "accounts"'
    """

    def __new__(cls: type[Self], table_name: _IntoIdent, name: str) -> Self:
        """Construct an ``ALTER TABLE ... RENAME TO`` statement.

        Args:
            table_name: Existing table identifier.
            name: unqualified new table name.
        """
        ...

    @property
    def name(self) -> str:
        """New table name."""

@typing.final
class AlterTableRenameColumn(AlterTable):
    """``ALTER TABLE ... RENAME COLUMN`` statement.

    Uses ``ALTER TABLE ... RENAME COLUMN ... TO ...`` on PostgreSQL, DuckDB,
    SQLite, MySQL, and Oracle, and adapts to ``EXEC sp_rename ..., 'COLUMN'``
    on MsSQL.

    Examples:
        >>> from rapidquery.ddl import AlterTableRenameColumn
        >>> from rapidquery.dialects import PostgreSQL
        >>> AlterTableRenameColumn("users", "old_name", "new_name").to_sql(PostgreSQL())
        'ALTER TABLE "users" RENAME COLUMN "old_name" TO "new_name"'
    """

    def __new__(cls: type[Self], table_name: _IntoIdent, from_name: str, to_name: str) -> Self:
        """Construct an ``ALTER TABLE ... RENAME COLUMN`` statement.

        Args:
            table_name: Target table identifier.
            from_name: existing column name.
            to_name: new column name.
        """
        ...

    @property
    def from_name(self) -> str:
        """Existing column name."""

    @property
    def to_name(self) -> str:
        """New column name."""

@typing.final
class AlterTableAddConstraint(AlterTable):
    """``ALTER TABLE ... ADD [CONSTRAINT]`` statement.

    Supported for all constraint kinds on PostgreSQL, MySQL, MsSQL, and
    Oracle; supported for ``PrimaryKeyConstraint`` and ``UniqueConstraint`` on
    DuckDB; raises ``WriteSQLError`` on SQLite (and on DuckDB for
    ``ForeignKeyConstraint`` and ``CheckConstraint``).

    Examples:
        >>> from rapidquery.ddl import AlterTableAddConstraint, UniqueConstraint
        >>> from rapidquery.dialects import PostgreSQL
        >>> AlterTableAddConstraint("users", UniqueConstraint("email", name="uq_email")).to_sql(PostgreSQL())
        'ALTER TABLE "users" ADD CONSTRAINT "uq_email" UNIQUE ("email")'
    """

    def __new__(cls: type[Self], table_name: _IntoIdent, constraint: Constraint) -> Self:
        """Construct an ``ALTER TABLE ... ADD CONSTRAINT`` statement.

        Args:
            table_name: Target table identifier.
            constraint: Table-level constraint to add.
        """
        ...

    @property
    def constraint(self) -> Constraint:
        """Constraint definition to add."""

@typing.final
class AlterTableDropConstraint(AlterTable):
    """``ALTER TABLE ... DROP CONSTRAINT`` statement.

    Supported on PostgreSQL, MsSQL, and Oracle; raises ``WriteSQLError`` on
    MySQL, DuckDB, and SQLite.

    Examples:
        >>> from rapidquery.ddl import AlterTableDropConstraint
        >>> from rapidquery.dialects import PostgreSQL
        >>> AlterTableDropConstraint("users", "uq_email").to_sql(PostgreSQL())
        'ALTER TABLE "users" DROP CONSTRAINT "uq_email"'
    """

    def __new__(cls: type[Self], table_name: _IntoIdent, name: str) -> Self:
        """Construct an ``ALTER TABLE ... DROP CONSTRAINT`` statement.

        Args:
            table_name: Target table identifier.
            name: Constraint name to drop.
        """
        ...

    @property
    def name(self) -> str:
        """Constraint name to drop."""

@typing.final
class CreateType(DataDefinitionLanguage):
    """``CREATE TYPE`` statement.

    Supports type aliases, enumerations, and composite/struct types across
    dialects:

    Examples:
        >>> from rapidquery.ddl import CreateType
        >>> from rapidquery.dialects import PostgreSQL
        >>> CreateType("status", ["pending", "shipped"]).to_sql(PostgreSQL())
        'CREATE TYPE "status" AS ENUM (E\\'pending\\', E\\'shipped\\')'
    """

    def __new__(
        cls: type[Self],
        name: _IntoIdent,
        data_type: _IntoDataType | list[str] | dict[str, _IntoDataType],
    ) -> Self:
        """Construct a ``CREATE TYPE`` statement.

        Args:
            name: Type name identifier (optionally schema-qualified).
            data_type: Base/collection data type string (or ``__data_type__``
                protocol object) for a type alias, a non-empty list of
                strings for an ``ENUM`` type, or a non-empty dict of field
                names to data types for a ``STRUCT`` / composite type.
        """
        ...

    @property
    def name(self) -> Ident:
        """Type identifier."""

    @property
    def data_type(self) -> str | list[str] | dict[str, str]:
        """Type definition (``str`` for alias, ``tuple`` for enum, ``dict`` for struct)."""

@typing.final
class DropType(DataDefinitionLanguage):
    """``DROP TYPE`` / ``DROP DOMAIN`` statement.

    Examples:
        >>> from rapidquery.ddl import DropType
        >>> from rapidquery.dialects import PostgreSQL
        >>> DropType("order_status", "ENUM", if_exists=True).to_sql(PostgreSQL())
        'DROP TYPE IF EXISTS "order_status"'
    """

    def __new__(
        cls: type[Self],
        name: _IntoIdent,
        kind: typing.Literal["TYPE", "ENUM", "STRUCT"] | str,
        *,
        if_exists: bool = False,
        behavior: typing.Literal["CASCADE", "RESTRICT"] | str | None = None,
    ) -> Self:
        """Construct a ``DROP TYPE`` / ``DROP DOMAIN`` statement.

        Args:
            name: Type name identifier (optionally schema-qualified).
            kind: Target type kind (``"TYPE"``, ``"ENUM"``, or ``"STRUCT"``),
                matching the shape used in ``CreateType``. Case-insensitive.
            if_exists: Emit ``IF EXISTS``.
            behavior: Emit ``CASCADE`` (``FORCE`` on Oracle) or ``RESTRICT``.
        """
        ...

    @property
    def name(self) -> Ident:
        """Type identifier."""

    @property
    def kind(self) -> typing.Literal["TYPE", "ENUM", "STRUCT"]:
        """Target type kind."""

    @property
    def if_exists(self) -> bool:
        """Whether ``IF EXISTS`` is set."""

    @property
    def behavior(self) -> typing.Literal["CASCADE", "RESTRICT"] | None:
        """``CASCADE``, ``RESTRICT``, or ``None``."""

@typing.final
class CreateSequence(DataDefinitionLanguage):
    """``CREATE SEQUENCE`` statement.

    Examples:
        >>> from rapidquery.ddl import CreateSequence
        >>> from rapidquery.dialects import PostgreSQL
        >>> CreateSequence("order_seq", start_with=100, increment_by=5).to_sql(PostgreSQL())
        'CREATE SEQUENCE "order_seq" START WITH 100 INCREMENT BY 5'
    """

    def __new__(
        cls: type[Self],
        name: _IntoIdent,
        *,
        if_not_exists: bool = False,
        start_with: int | None = None,
        increment_by: int | None = None,
        min_value: int | None = None,
        max_value: int | None = None,
        cycle: bool | None = None,
        extra: str | None = None,
    ) -> Self:
        """Construct a ``CREATE SEQUENCE`` statement.

        Args:
            name: Sequence name identifier.
            if_not_exists: Emit ``IF NOT EXISTS`` (on MsSQL, wraps with
                ``IF OBJECT_ID(..., 'SO') IS NULL BEGIN ...; END;``).
            start_with: Initial sequence value (``START WITH <n>``).
            increment_by: Step added on each sequence advance (``INCREMENT BY <n>``;
                must not be ``0``).
            min_value: Minimum allowed sequence value (``MINVALUE <n>``).
            max_value: Maximum allowed sequence value (``MAXVALUE <n>``).
            cycle: Emit ``CYCLE`` when ``True``, ``NO CYCLE`` (or ``NOCYCLE`` on
                Oracle) when ``False``, or omit the clause when ``None``.
            extra: Extra raw SQL appended after the other clauses.

        Raises:
            ValueError: If ``increment_by`` is ``0``, or ``min_value > max_value``.
        """
        ...

    @property
    def name(self) -> Ident:
        """Sequence identifier."""

    @property
    def if_not_exists(self) -> bool:
        """Whether ``IF NOT EXISTS`` is enabled."""

    @property
    def start_with(self) -> int | None:
        """Initial sequence value, or ``None``."""

    @property
    def increment_by(self) -> int | None:
        """Step value added per advance, or ``None``."""

    @property
    def min_value(self) -> int | None:
        """Minimum sequence value, or ``None``."""

    @property
    def max_value(self) -> int | None:
        """Maximum sequence value, or ``None``."""

    @property
    def cycle(self) -> bool | None:
        """Whether cycling is enabled (``True``), disabled (``False``), or omitted (``None``)."""

    @property
    def extra(self) -> str | None:
        """Extra raw SQL, or ``None``."""

@typing.final
class DropSequence(DataDefinitionLanguage):
    """``DROP SEQUENCE`` statement.

    Examples:
        >>> from rapidquery.ddl import DropSequence
        >>> from rapidquery.dialects import PostgreSQL
        >>> DropSequence("order_seq").to_sql(PostgreSQL())
        'DROP SEQUENCE "order_seq"'
    """

    def __new__(
        cls: type[Self],
        name: _IntoIdent,
        *,
        if_exists: bool = False,
    ) -> Self:
        """Construct a ``DROP SEQUENCE`` statement.

        Args:
            name: Sequence name identifier. A multipart name is allowed.
            if_exists: Emit ``IF EXISTS``.
        """
        ...

    @property
    def name(self) -> Ident:
        """Sequence identifier."""

    @property
    def if_exists(self) -> bool:
        """Whether the statement writes ``IF EXISTS``."""

@typing.final
class AlterSequence(DataDefinitionLanguage):
    """``ALTER SEQUENCE`` statement.

    Examples:
        >>> from rapidquery.ddl import AlterSequence
        >>> from rapidquery.dialects import PostgreSQL
        >>> AlterSequence("order_seq", increment_by=5, start_with=500).to_sql(PostgreSQL())
        'ALTER SEQUENCE "order_seq" INCREMENT BY 5 RESTART WITH 500'
    """

    def __new__(
        cls: type[Self],
        name: _IntoIdent,
        *,
        if_exists: bool = False,
        start_with: int | None = None,
        increment_by: int | None = None,
        min_value: int | None = None,
        max_value: int | None = None,
        cycle: bool | None = None,
        extra: str | None = None,
    ) -> Self:
        """Construct an ``ALTER SEQUENCE`` statement.

        Args:
            name: Sequence name identifier. A multipart name is allowed.
            if_exists: Emit ``IF EXISTS`` (on MsSQL, wraps with
                ``IF OBJECT_ID(..., 'SO') IS NOT NULL BEGIN ...; END;``).
            start_with: Restart value rendered as ``RESTART WITH <n>`` (or
                ``RESTART START WITH <n>`` on Oracle).
            increment_by: New step added on each sequence advance
                (``INCREMENT BY <n>``; must not be ``0``).
            min_value: Minimum allowed sequence value (``MINVALUE <n>``).
            max_value: Maximum allowed sequence value (``MAXVALUE <n>``).
            cycle: Emit ``CYCLE`` when ``True``, ``NO CYCLE`` (or ``NOCYCLE`` on
                Oracle) when ``False``, or omit the clause when ``None``.
            extra: Extra raw SQL appended after the other clauses (for example ``"CACHE 20"``).

        Raises:
            ValueError: If no option or ``extra`` clause is provided,
                ``increment_by`` is ``0``, or ``min_value > max_value``.
        """
        ...

    @property
    def name(self) -> Ident:
        """Sequence identifier."""

    @property
    def if_exists(self) -> bool:
        """Whether ``IF EXISTS`` is enabled."""

    @property
    def start_with(self) -> int | None:
        """Restart sequence value (``RESTART [START] WITH <n>``), or ``None``."""

    @property
    def increment_by(self) -> int | None:
        """Step value added per advance, or ``None``."""

    @property
    def min_value(self) -> int | None:
        """Minimum sequence value, or ``None``."""

    @property
    def max_value(self) -> int | None:
        """Maximum sequence value, or ``None``."""

    @property
    def cycle(self) -> bool | None:
        """Whether cycling is enabled (``True``), disabled (``False``), or omitted (``None``)."""

    @property
    def extra(self) -> str | None:
        """Extra raw SQL, or ``None``."""
