import pytest

from rapidquery import dialects, expr
from rapidquery.exceptions import WriteSQLError


@pytest.mark.parametrize(
    ("d", "name"),
    (
        (dialects.DuckDB(), "duckdb"),
        (dialects.MySQL(), "mysql"),
        (dialects.MsSQL(), "mssql"),
        (dialects.Oracle(), "oracle"),
        (dialects.PostgreSQL(), "postgresql"),
        (dialects.SQLite(), "sqlite"),
    ),
)
def test_dialect_basics(d: dialects.Dialect, name: str):
    assert isinstance(d, dialects.Dialect)
    assert d.name() == name

    map = {d: 1, d.name(): 2}
    assert map[d] == 1


class TestDataTypeCorrection:
    @pytest.mark.parametrize(
        ("data_type", "expected"),
        (
            ("booleaN", "booleaN"),
            ("CUSTOMTYPE", "CUSTOMTYPE"),
            ("ARRAY[5]", "ARRAY[5]"),
            ("timestamptz", "timestamptz"),
            ("timestamp with timezone", "TIMESTAMPTZ"),
            ("timestamp with time zone", "TIMESTAMPTZ"),
            ("timestamp without timezone", "TIMESTAMP"),
            ("TIMESTAMp Without tIme zone", "TIMESTAMP"),
        ),
    )
    def test_duckdb(self, data_type: str, expected: str | None):
        if expected is None:
            with pytest.raises(WriteSQLError):
                dialects.DuckDB().translate_data_type(data_type)
        else:
            assert dialects.DuckDB().translate_data_type(data_type) == expected

    @pytest.mark.parametrize(
        ("data_type", "expected"),
        (
            ("INt", "INt"),
            ("CUSTOMTYPE", "CUSTOMTYPE"),
            ("ARRAY[5]", None),
            ("INTERVAL YEAR", None),
            ("booleaN", "BIT"),
            ("integer", "INT"),
            ("double", "FLOAT"),
            ("uuID", "UNIQUEIDENTIFIER"),
            ("timestamp", "DATETIME"),
            ("timestamp without timezone", "DATETIME"),
            ("timestamp without time zone", "DATETIME"),
            ("timestamptz", "DATETIMEOFFSET"),
            ("timestamp with timezone", "DATETIMEOFFSET"),
            ("timestamp with time zone", "DATETIMEOFFSET"),
            ("blob", "BINARY"),
            ("blob(2, 3)", "BINARY(2, 3)"),
            ("string", "TEXT"),
            ("string(234)", "VARCHAR(234)"),
        ),
    )
    def test_mssql(self, data_type: str, expected: str | None):
        if expected is None:
            with pytest.raises(WriteSQLError):
                dialects.MsSQL().translate_data_type(data_type)
        else:
            assert dialects.MsSQL().translate_data_type(data_type) == expected

    @pytest.mark.parametrize(
        ("data_type", "expected"),
        (
            ("INt", "INt"),
            ("CUSTOMTYPE", None),
            ("ARRAY[5]", None),
            ("INTERVAL YEAR", None),
            ("booleaN", "TINYINT(1)"),
            ("integer", "integer"),
            ("string", "TEXT"),
            ("string(12)", "VARCHAR(12)"),
            ("timestamptz", "TIMESTAMP"),
            ("timestamp with timezone", "TIMESTAMP"),
            ("timestamp with time zone", "TIMESTAMP"),
        ),
    )
    def test_mysql(self, data_type: str, expected: str | None):
        if expected is None:
            with pytest.raises(WriteSQLError):
                dialects.MySQL().translate_data_type(data_type)
        else:
            assert dialects.MySQL().translate_data_type(data_type) == expected

    @pytest.mark.parametrize(
        ("data_type", "expected"),
        (
            ("INt", "INt"),
            ("CUSTOMTYPE", "CUSTOMTYPE"),
            ("ARRAY[5]", None),
            ("INTERVAL YEAR", "INTERVAL YEAR"),
            ("double", "DOUBLE PRECISION"),
            ("bigint", "NUMBER(64, 0)"),
            ("string", "VARCHAR2(4000)"),
            ("string(128)", "VARCHAR2(128)"),
            ("timestamptz", "TIMESTAMP WITH TIME ZONE"),
            ("timestamp with timezone", "TIMESTAMP WITH TIME ZONE"),
            ("timestamp without timezone", "TIMESTAMP"),
            ("timestamp without time zone", "TIMESTAMP"),
            ("binary", "BLOB"),
        ),
    )
    def test_oracle(self, data_type: str, expected: str | None):
        if expected is None:
            with pytest.raises(WriteSQLError):
                dialects.Oracle().translate_data_type(data_type)
        else:
            assert dialects.Oracle().translate_data_type(data_type) == expected

    @pytest.mark.parametrize(
        ("data_type", "expected"),
        (
            ("booleaN", "booleaN"),
            ("CUSTOMTYPE", "CUSTOMTYPE"),
            ("ARRAY[5]", "ARRAY[5]"),
            ("timestamptz", "timestamptz"),
            ("timestamp with timezone", "TIMESTAMPTZ"),
            ("timestamp with time zone", "TIMESTAMPTZ"),
            ("timestamp without timezone", "TIMESTAMP WITHOUT TIME ZONE"),
            ("time with timezone", "TIME WITH TIME ZONE"),
            ("time without timezone", "TIME WITHOUT TIME ZONE"),
        ),
    )
    def test_postgresql(self, data_type: str, expected: str | None):
        if expected is None:
            with pytest.raises(WriteSQLError):
                dialects.PostgreSQL().translate_data_type(data_type)
        else:
            assert dialects.PostgreSQL().translate_data_type(data_type) == expected
