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


class TestCreateType:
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


class TestDropType:
    def test_construction_and_getters(self):
        stmt = ddl.DropType("email_type", "type")
        assert isinstance(stmt, ddl.DataDefinitionLanguage)
        assert stmt.name == expr.Ident("email_type")
        assert stmt.kind == "TYPE"
        assert stmt.if_exists is False
        assert stmt.behavior is None
        assert repr(stmt) == 'DropType(Ident("email_type"), "TYPE")'

        full = ddl.DropType(
            expr.Ident("app", "order_status"),
            "Enum",
            if_exists=True,
            behavior="cascade",
        )
        assert full.name == expr.Ident("app", "order_status")
        assert full.kind == "ENUM"
        assert full.if_exists is True
        assert full.behavior == "CASCADE"
        assert repr(full) == 'DropType(Ident("app", "order_status"), "ENUM", if_exists=True, behavior="CASCADE")'

        struct_stmt = ddl.DropType("address_type", "struct", behavior="restrict")
        assert struct_stmt.kind == "STRUCT"
        assert struct_stmt.behavior == "RESTRICT"
        assert repr(struct_stmt) == 'DropType(Ident("address_type"), "STRUCT", behavior="RESTRICT")'

    def test_eq_and_hash(self):
        a = ddl.DropType("status", "ENUM")
        b = ddl.DropType(expr.Ident("status"), "enum", if_exists=False)
        c = ddl.DropType("status", "TYPE")
        d = ddl.DropType("status", "ENUM", if_exists=True)
        e = ddl.DropType("status", "ENUM", behavior="CASCADE")

        assert a == b
        assert hash(a) == hash(b)
        assert a != c
        assert a != d
        assert a != e
        assert a != "status"
        assert len({a, b, c, d, e}) == 4

    def test_validation_errors(self):
        with pytest.raises(TypeError):
            _ = ddl.DropType("t")  # ty: ignore[missing-argument]

        with pytest.raises(TypeError):
            _ = ddl.DropType(["app", "t"], "TYPE")  # ty: ignore[invalid-argument-type]

        with pytest.raises(ValueError):
            _ = ddl.DropType("t", "ALIAS")

        with pytest.raises(ValueError):
            _ = ddl.DropType("t", "INVALID")

        with pytest.raises(ValueError):
            _ = ddl.DropType("t", "TYPE", behavior="FORCE")

    def test_drop_type_kind_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.DropType(expr.Ident("app", "email_type"), "TYPE")
        if isinstance(dialect, (dialects.PostgreSQL, dialects.Oracle)):
            assert stmt.to_sql(dialect) == 'DROP DOMAIN "app"."email_type"'
        elif isinstance(dialect, dialects.DuckDB):
            assert stmt.to_sql(dialect) == 'DROP TYPE "app"."email_type"'
        elif isinstance(dialect, dialects.MsSQL):
            assert stmt.to_sql(dialect) == "DROP TYPE [app].[email_type]"
        else:
            with pytest.raises(WriteSQLError, match="DROP TYPE is not supported"):
                _ = stmt.to_sql(dialect)

    def test_drop_enum_kind_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.DropType("order_status", "ENUM", if_exists=True)
        if isinstance(dialect, dialects.Oracle):
            assert stmt.to_sql(dialect) == 'DROP DOMAIN IF EXISTS "order_status"'
        elif isinstance(dialect, (dialects.PostgreSQL, dialects.DuckDB)):
            assert stmt.to_sql(dialect) == 'DROP TYPE IF EXISTS "order_status"'
        elif isinstance(dialect, dialects.MsSQL):
            with pytest.raises(WriteSQLError, match="ENUM in DROP TYPE is not supported"):
                _ = stmt.to_sql(dialect)
        else:
            with pytest.raises(WriteSQLError, match="DROP TYPE is not supported"):
                _ = stmt.to_sql(dialect)

    def test_drop_struct_kind_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.DropType("address_type", "STRUCT")
        if isinstance(dialect, (dialects.PostgreSQL, dialects.Oracle, dialects.DuckDB)):
            assert stmt.to_sql(dialect) == 'DROP TYPE "address_type"'
        elif isinstance(dialect, dialects.MsSQL):
            with pytest.raises(WriteSQLError, match="STRUCT in DROP TYPE is not supported"):
                _ = stmt.to_sql(dialect)
        else:
            with pytest.raises(WriteSQLError, match="DROP TYPE is not supported"):
                _ = stmt.to_sql(dialect)

    def test_if_exists(self):
        assert ddl.DropType("email_type", "TYPE", if_exists=True).to_sql(dialects.PostgreSQL()) == (
            'DROP DOMAIN IF EXISTS "email_type"'
        )
        assert ddl.DropType("email_type", "TYPE", if_exists=True).to_sql(dialects.Oracle()) == (
            'DROP DOMAIN IF EXISTS "email_type"'
        )
        assert ddl.DropType("email_type", "TYPE", if_exists=True).to_sql(dialects.DuckDB()) == (
            'DROP TYPE IF EXISTS "email_type"'
        )
        assert ddl.DropType("email_type", "TYPE", if_exists=True).to_sql(dialects.MsSQL()) == (
            "DROP TYPE IF EXISTS [email_type]"
        )

    def test_behaviors(self):
        cascade_type = ddl.DropType("email_type", "TYPE", behavior="CASCADE")
        cascade_enum = ddl.DropType("order_status", "ENUM", behavior="CASCADE")
        cascade_struct = ddl.DropType("addr", "STRUCT", if_exists=True, behavior="CASCADE")

        assert cascade_type.to_sql(dialects.PostgreSQL()) == 'DROP DOMAIN "email_type" CASCADE'
        assert cascade_type.to_sql(dialects.DuckDB()) == 'DROP TYPE "email_type" CASCADE'
        assert cascade_type.to_sql(dialects.Oracle()) == 'DROP DOMAIN "email_type" FORCE'
        assert cascade_enum.to_sql(dialects.Oracle()) == 'DROP DOMAIN "order_status" FORCE'
        assert cascade_struct.to_sql(dialects.Oracle()) == 'DROP TYPE IF EXISTS "addr" FORCE'

        with pytest.raises(WriteSQLError, match="CASCADE in DROP TYPE is not supported"):
            _ = cascade_type.to_sql(dialects.MsSQL())

        restrict_type = ddl.DropType("email_type", "TYPE", behavior="RESTRICT")
        assert restrict_type.to_sql(dialects.PostgreSQL()) == 'DROP DOMAIN "email_type" RESTRICT'
        assert restrict_type.to_sql(dialects.DuckDB()) == 'DROP TYPE "email_type" RESTRICT'

        for unsupported in (dialects.Oracle(), dialects.MsSQL()):
            with pytest.raises(WriteSQLError, match="RESTRICT in DROP TYPE is not supported"):
                _ = restrict_type.to_sql(unsupported)


class TestAlterType:
    def test_rename_construction_and_repr(self):
        stmt = ddl.AlterTypeRename("old_status", "new_status")

        assert isinstance(stmt, ddl.DataDefinitionLanguage)
        assert stmt.name == expr.Ident("old_status")
        assert stmt.to_name == "new_status"
        assert repr(stmt) == 'AlterTypeRename(Ident("old_status"), "new_status")'

    def test_add_value_construction_and_repr(self):
        stmt = ddl.AlterTypeAddValue("status", "archived")

        assert stmt.name == expr.Ident("status")
        assert stmt.value == "archived"
        assert stmt.position is None
        assert repr(stmt) == 'AlterTypeAddValue(Ident("status"), "archived")'

        before = ddl.AlterTypeAddValue(
            "status",
            "archived",
            position=("BEFORE", "active"),
        )
        after = ddl.AlterTypeAddValue(
            "status",
            "archived",
            position=("AFTER", "active"),
        )

        assert before.position == ("BEFORE", "active")
        assert after.position == ("AFTER", "active")
        assert repr(after) == (
            'AlterTypeAddValue(Ident("status"), "archived", position=("AFTER", "active"))'
        )

    def test_rename_value_construction_and_repr(self):
        stmt = ddl.AlterTypeRenameValue("status", "pending", "waiting")

        assert stmt.name == expr.Ident("status")
        assert stmt.old_value == "pending"
        assert stmt.new_value == "waiting"
        assert repr(stmt) == (
            'AlterTypeRenameValue(Ident("status"), "pending", "waiting")'
        )

    def test_validation_errors(self):
        with pytest.raises(ValueError, match="new type name cannot be empty"):
            ddl.AlterTypeRename("status", "")

        with pytest.raises(ValueError, match="enum value cannot be empty"):
            ddl.AlterTypeAddValue("status", "")

        with pytest.raises(ValueError, match="position"):
            ddl.AlterTypeAddValue("status", "archived", position=("INVALID", "active"))

        with pytest.raises(ValueError, match="position reference value cannot be empty"):
            ddl.AlterTypeAddValue("status", "archived", position=("AFTER", ""))

        with pytest.raises(ValueError, match="enum values cannot be empty"):
            ddl.AlterTypeRenameValue("status", "", "waiting")

        with pytest.raises(ValueError, match="enum values cannot be empty"):
            ddl.AlterTypeRenameValue("status", "pending", "")

    def test_rename_type_postgresql(self):
        stmt = ddl.AlterTypeRename("old_status", "new_status")

        assert stmt.to_sql(dialects.PostgreSQL()) == (
            'ALTER TYPE "old_status" RENAME TO "new_status"'
        )

    def test_rename_type_mssql(self):
        stmt = ddl.AlterTypeRename("old_status", "new_status")

        assert stmt.to_sql(dialects.MsSQL()) == (
            "EXEC sp_rename N'[old_status]', N'new_status', 'USERDATATYPE'"
        )

    def test_add_enum_value_postgresql(self):
        stmt = ddl.AlterTypeAddValue("status", "archived")

        assert stmt.to_sql(dialects.PostgreSQL()) == (
            'ALTER TYPE "status" ADD VALUE E\'archived\''
        )

    def test_add_enum_value_position_postgresql(self):
        before = ddl.AlterTypeAddValue(
            "status", "archived", position=("BEFORE", "active")
        )
        after = ddl.AlterTypeAddValue(
            "status", "archived", position=("AFTER", "active")
        )

        assert before.to_sql(dialects.PostgreSQL()) == (
            'ALTER TYPE "status" ADD VALUE E\'archived\' BEFORE E\'active\''
        )
        assert after.to_sql(dialects.PostgreSQL()) == (
            'ALTER TYPE "status" ADD VALUE E\'archived\' AFTER E\'active\''
        )

    def test_rename_enum_value_postgresql(self):
        stmt = ddl.AlterTypeRenameValue("status", "pending", "waiting")

        assert stmt.to_sql(dialects.PostgreSQL()) == (
            'ALTER TYPE "status" RENAME VALUE E\'pending\' TO E\'waiting\''
        )

    def test_unsupported_dialects(self):
        statements = (
            ddl.AlterTypeAddValue("status", "archived"),
            ddl.AlterTypeRenameValue("status", "pending", "waiting"),
        )

        for dialect in (
            dialects.DuckDB(),
            dialects.MySQL(),
            dialects.MsSQL(),
            dialects.SQLite(),
            dialects.Oracle(),
        ):
            for stmt in statements:
                with pytest.raises(WriteSQLError):
                    stmt.to_sql(dialect)
