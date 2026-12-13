import pytest

from rapidquery import ddl, dialects, expr
from rapidquery.exceptions import WriteSQLError


class CustomDataType:
    def __init__(self, dt: str) -> None:
        self._dt = dt

    @property
    def __data_type__(self) -> str:
        return self._dt


class BadDataType:
    __data_type__ = 123


class TestCreateTypeBasics:
    def test_type_alias_construction_and_getters(self):
        stmt = ddl.CreateType("email_type", "VARCHAR(255)")
        assert isinstance(stmt, ddl.DataDefinitionLanguage)
        assert stmt.name == expr.Ident("email_type")
        assert stmt.data_type == "VARCHAR(255)"
        assert repr(stmt) == 'CreateType(Ident("email_type"), "VARCHAR(255)")'

        proto = ddl.CreateType(expr.Ident("app", "email_type"), CustomDataType("VARCHAR(100)"))
        assert proto.name == expr.Ident("app", "email_type")
        assert proto.data_type == "VARCHAR(100)"
        assert repr(proto) == 'CreateType(Ident("app", "email_type"), "VARCHAR(100)")'

    def test_enum_construction_and_getters(self):
        stmt = ddl.CreateType("order_status", ["pending", "shipped", "delivered"])
        assert stmt.name == expr.Ident("order_status")
        assert stmt.data_type == ["pending", "shipped", "delivered"]
        assert repr(stmt) == 'CreateType(Ident("order_status"), ["pending", "shipped", "delivered"])'

        from_tuple = ddl.CreateType("order_status", ["pending", "shipped"])
        assert from_tuple.data_type == ["pending", "shipped"]

        from_seq = ddl.CreateType("order_status", ["a", "b"])
        assert from_seq.data_type == ["a", "b"]

    def test_struct_construction_and_getters(self):
        stmt = ddl.CreateType(
            "address_type",
            {"street": "VARCHAR(100)", "zip": CustomDataType("VARCHAR(10)")},
        )
        assert stmt.name == expr.Ident("address_type")
        assert stmt.data_type == {"street": "VARCHAR(100)", "zip": "VARCHAR(10)"}
        assert repr(stmt) == 'CreateType(Ident("address_type"), {"street": "VARCHAR(100)", "zip": "VARCHAR(10)"})'

        proxy = ddl.CreateType("address_type", {"street": "VARCHAR(100)", "zip": "VARCHAR(10)"})
        assert proxy.data_type == {"street": "VARCHAR(100)", "zip": "VARCHAR(10)"}

    def test_eq_and_hash(self):
        a = ddl.CreateType("status", ["pending", "done"])
        b = ddl.CreateType(expr.Ident("status"), ["pending", "done"])
        c = ddl.CreateType("status", ["pending"])
        d = ddl.CreateType("status", "VARCHAR(20)")
        e = ddl.CreateType("addr", {"street": "VARCHAR", "zip": "VARCHAR"})
        f = ddl.CreateType("addr", {"street": "VARCHAR", "zip": "VARCHAR"})

        assert a == b
        assert hash(a) == hash(b)
        assert a != c
        assert a != d
        assert a != "status"
        assert e == f
        assert hash(e) == hash(f)
        assert len({a, b, c, e, f}) == 3

    def test_validation_errors(self):
        with pytest.raises(ValueError, match="enum values cannot be empty"):
            _ = ddl.CreateType("s", [])

        with pytest.raises(ValueError, match="struct fields cannot be empty"):
            _ = ddl.CreateType("s", {})

        with pytest.raises(ValueError, match="struct field name cannot be empty"):
            _ = ddl.CreateType("s", {"": "INT"})

        with pytest.raises(TypeError):
            _ = ddl.CreateType("s", 123)  # ty: ignore[invalid-argument-type]

        with pytest.raises(TypeError):
            _ = ddl.CreateType("s", b"VARCHAR")  # ty: ignore[invalid-argument-type]

        with pytest.raises(TypeError):
            _ = ddl.CreateType("s", bytearray(b"VARCHAR"))  # ty: ignore[invalid-argument-type]

        with pytest.raises(TypeError):
            _ = ddl.CreateType("s", ["ok", 1])  # ty: ignore[invalid-argument-type]

        with pytest.raises(TypeError):
            _ = ddl.CreateType("s", {1: "INT"})  # ty: ignore[invalid-argument-type]

        with pytest.raises(TypeError):
            _ = ddl.CreateType("s", {"f": 123})  # ty: ignore[invalid-argument-type]

        with pytest.raises(TypeError):
            _ = ddl.CreateType("s", BadDataType())  # ty: ignore[invalid-argument-type]


class TestCreateTypeSQL:
    def test_type_alias_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.CreateType(expr.Ident("app", "email_type"), "VARCHAR(255)")

        if isinstance(dialect, dialects.DuckDB):
            assert stmt.to_sql(dialect) == 'CREATE TYPE "app"."email_type" AS VARCHAR(255)'
        elif isinstance(dialect, (dialects.PostgreSQL, dialects.Oracle)):
            assert stmt.to_sql(dialect) == 'CREATE DOMAIN "app"."email_type" AS VARCHAR(255)'
        elif isinstance(dialect, dialects.MsSQL):
            assert stmt.to_sql(dialect) == "CREATE TYPE [app].[email_type] FROM VARCHAR(255)"
        else:
            with pytest.raises(WriteSQLError, match="CREATE TYPE is not supported"):
                _ = stmt.to_sql(dialect)

    def test_type_normalization_and_arrays(self):
        string_alias = ddl.CreateType("short_text", "STRING(50)")
        assert string_alias.to_sql(dialects.DuckDB()) == 'CREATE TYPE "short_text" AS STRING(50)'
        assert string_alias.to_sql(dialects.PostgreSQL()) == 'CREATE DOMAIN "short_text" AS STRING(50)'
        assert string_alias.to_sql(dialects.Oracle()) == 'CREATE DOMAIN "short_text" AS VARCHAR2(50)'
        assert string_alias.to_sql(dialects.MsSQL()) == "CREATE TYPE [short_text] FROM VARCHAR(50)"

        arr_alias = ddl.CreateType("tag_list", "VARCHAR(50)[]")
        assert arr_alias.to_sql(dialects.DuckDB()) == 'CREATE TYPE "tag_list" AS VARCHAR(50)[]'
        assert arr_alias.to_sql(dialects.PostgreSQL()) == 'CREATE DOMAIN "tag_list" AS VARCHAR(50)[]'

        # Oracle and MsSQL reject array data types via DataType validation
        for unsupported in (dialects.Oracle(), dialects.MsSQL()):
            with pytest.raises(WriteSQLError, match="data type is not supported"):
                _ = arr_alias.to_sql(unsupported)

    def test_enum_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.CreateType("order_status", ["pending", "shipped", "delivered"])

        if isinstance(dialect, (dialects.DuckDB, dialects.PostgreSQL)):
            assert stmt.to_sql(dialect) == (
                "CREATE TYPE \"order_status\" AS ENUM (E'pending', E'shipped', E'delivered')"
            )
        elif isinstance(dialect, dialects.Oracle):
            assert stmt.to_sql(dialect) == (
                "CREATE DOMAIN \"order_status\" AS VARCHAR2(9) CHECK (VALUE IN ('pending', 'shipped', 'delivered'))"
            )
        elif isinstance(dialect, dialects.MsSQL):
            with pytest.raises(WriteSQLError, match="ENUM in CREATE TYPE is not supported"):
                _ = stmt.to_sql(dialect)
        else:
            with pytest.raises(WriteSQLError, match="CREATE TYPE is not supported"):
                _ = stmt.to_sql(dialect)

    def test_struct_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.CreateType("address_type", {"street": "STRING(100)", "zip": "VARCHAR(10)"})

        if isinstance(dialect, dialects.DuckDB):
            assert stmt.to_sql(dialect) == (
                'CREATE TYPE "address_type" AS STRUCT("street" STRING(100), "zip" VARCHAR(10))'
            )
        elif isinstance(dialect, dialects.PostgreSQL):
            assert stmt.to_sql(dialect) == 'CREATE TYPE "address_type" AS ("street" STRING(100), "zip" VARCHAR(10))'
        elif isinstance(dialect, dialects.Oracle):
            assert stmt.to_sql(dialect) == (
                'CREATE TYPE "address_type" AS OBJECT ("street" VARCHAR2(100), "zip" VARCHAR(10))'
            )
        elif isinstance(dialect, dialects.MsSQL):
            with pytest.raises(WriteSQLError, match="STRUCT in CREATE TYPE is not supported"):
                _ = stmt.to_sql(dialect)
        else:
            with pytest.raises(WriteSQLError, match="CREATE TYPE is not supported"):
                _ = stmt.to_sql(dialect)

    def test_struct_identifier_escaping_and_unsupported_field_type(self):
        stmt = ddl.CreateType("weird", {'a"b': "VARCHAR(10)"})
        assert stmt.to_sql(dialects.PostgreSQL()) == 'CREATE TYPE "weird" AS ("a""b" VARCHAR(10))'

        bad = ddl.CreateType("bad", {"tags": "VARCHAR(10)[]"})
        with pytest.raises(WriteSQLError, match="data type is not supported"):
            _ = bad.to_sql(dialects.Oracle())
