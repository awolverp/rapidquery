import typing

from _typeshed import Self

from .dialects import Dialect
from .expr import Expr, Ident, _IntoExprIdent, _IntoIdent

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
