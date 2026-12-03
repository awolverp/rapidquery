import typing

from _typeshed import Self

from .dialects import Dialect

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
