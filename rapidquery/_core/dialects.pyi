from _typeshed import Self

class Dialect:
    """Base class for supported dialects"""

    def name(self) -> str:
        """Returns dialect name (lowercase)"""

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
