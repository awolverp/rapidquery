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
        >>> DropIndex("idx_users_email", if_exists=True).to_sql(PostgreSQL())
        'DROP INDEX IF EXISTS "idx_users_email"'
    """

    def __new__(
        cls: type[Self],
        name: str,
        *,
        table_name: _IntoExprIdent | None = None,
        if_exists: bool = False,
        behavior: typing.Literal["CASCADE", "RESTRICT"] | str | None = None,
    ) -> Self:
        """Construct a ``DROP INDEX`` statement.

        Args:
            name: Index name.
            table_name: Table name. Required on dialects using ``ON <table>``
                (MySQL, MsSQL). Recommended to specify it.
            if_exists: Emit ``IF EXISTS``.
            behavior: Emit ``CASCADE`` or ``RESTRICT``.
        """
        ...

    @property
    def name(self) -> str:
        """Index name."""

    @property
    def table_name(self) -> Ident | None:
        """Target table identifier, or ``None``."""

    @property
    def if_exists(self) -> bool:
        """Whether ``IF EXISTS`` is set."""

    @property
    def behavior(self) -> typing.Literal["CASCADE", "RESTRICT"] | None:
        """``CASCADE``, ``RESTRICT``, or ``None``."""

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
