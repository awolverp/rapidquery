from _typeshed import Self

from .expr import _IntoDataType

class Dialect:
    """Base class for supported dialects"""

    def name(self) -> str:
        """Returns dialect name (lowercase)"""

    def translate_data_type(self, data_type: _IntoDataType) -> str:
        """
        Translates and adapts the `data_type` to the dialect. In simple terms, tries to
        correct the `data_type` to work with the dialect.

        Args:
            data_type: Your data type target.

        Returns:
            Returns the exact `data_type` if no correction is needed, otherwise returns the corrected data type.

        Raises:
            rapidquery.exceptions.WriteSQL: If data type is not supported by this
                this dialect at all. Most of the dialect never raise because
                they support custom types, so they may return invalid data types.

        Note:
            SQLite dialect doesn't care about data types, so this method always echos the `data_type`.

        Example:
            >>> # Keeps spelling when no correction is needed
            >>> assert DuckDB().translate_data_type("BooLean") == "BooLean"
            >>> # Corrects `data_type` when needed
            >>> assert DuckDB().translate_data_type("timestamp without timezone") == "TIMESTAMP"
            >>> # DuckDB supports custom types, so never fails
            >>> assert DuckDB().translate_data_type("HelloWorld") == "HelloWorld"
            >>> # MySQL does not support custom types
            >>> MySQL().translate_data_type("HelloWorld")
            rapidquery.exceptions.WriteSQLError: HelloWorld data type is not supported by this dialect
        """

    def __hash__(self) -> int: ...
    def __eq__(self, value: object, /) -> bool: ...

class DuckDB(Dialect):
    """DuckDB dialect

    This dialect is not tested completely and is still in preview mode.
    """

    def __new__(cls: type[Self]) -> Self: ...

class MsSQL(Dialect):
    """MsSQL dialect

    This dialect is not tested completely and is still in preview mode.
    """

    def __new__(cls: type[Self]) -> Self: ...

class MySQL(Dialect):
    """MySQL dialect

    This dialect is not tested completely and is still in preview mode.
    """

    def __new__(cls: type[Self]) -> Self: ...

class Oracle(Dialect):
    """Oracle dialect

    This dialect is not tested completely and is still in preview mode.
    """

    def __new__(cls: type[Self]) -> Self: ...

class PostgreSQL(Dialect):
    """PostgreSQL dialect

    This dialect is not tested completely and is still in preview mode.
    """

    def __new__(cls: type[Self]) -> Self: ...

class SQLite(Dialect):
    """SQLite dialect

    This dialect is not tested completely and is still in preview mode.
    """

    def __new__(cls: type[Self]) -> Self: ...
