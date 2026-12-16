class RapidqueryError(Exception):
    """
    Base class of all rapidquery custom errors: `SerializeError`, `WriteSQLError`
    """

class SerializeError(RapidqueryError):
    """
    A serializer returned an error, maybe because:
    - Developer tried to serialize a value into wrong SQL data type,
    - or an overflow error occured while serializing the value.
    """

class WriteSQLError(RapidqueryError):
    """
    There's a problem to render and write SQL for an AST, maybe because:
    - Dialect does not support something in that,
    - or you're trying to create an invalid SQL and we cannot correct it
    """
