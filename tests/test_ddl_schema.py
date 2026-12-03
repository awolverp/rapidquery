import pytest

from rapidquery import ddl, dialects
from rapidquery.exceptions import WriteSQLError


class TestCreateSchema:
    def test_new(self):
        stmt = ddl.CreateSchema("name")
        assert stmt.name == "name"
        assert stmt.if_not_exists is False
        assert stmt.authorization is None

        stmt = ddl.CreateSchema("name", if_not_exists=True, authorization="auth")
        assert stmt.name == "name"
        assert stmt.if_not_exists is True
        assert stmt.authorization == "auth"

    def test_unsupported(self):
        stmt = ddl.CreateSchema("name")

        with pytest.raises(WriteSQLError, match="^CREATE SCHEMA is not supported"):
            _ = stmt.to_sql(dialects.SQLite())

    def test_supported(self):
        stmt = ddl.CreateSchema("name")
        assert stmt.to_sql(dialects.PostgreSQL()) == 'CREATE SCHEMA "name"'

    def test_if_not_exists(self):
        stmt = ddl.CreateSchema("name", if_not_exists=True)
        assert stmt.if_not_exists is True

        assert stmt.to_sql(dialects.PostgreSQL()) == 'CREATE SCHEMA IF NOT EXISTS "name"'

        # MsSQL is special
        assert stmt.to_sql(dialects.MsSQL()) == "IF SCHEMA_ID(N'name') IS NULL EXEC('CREATE SCHEMA [name]')"

    def test_authorization(self):
        stmt = ddl.CreateSchema("name", authorization="user")
        assert stmt.authorization == "user"

        # Unsupported authorization
        with pytest.raises(WriteSQLError, match="AUTHORIZATION in CREATE SCHEMA"):
            _ = stmt.to_sql(dialects.DuckDB())

        # Supported authorization
        assert stmt.to_sql(dialects.PostgreSQL()) == 'CREATE SCHEMA "name" AUTHORIZATION "user"'


class TestDropSchema:
    def test_new(self):
        stmt = ddl.DropSchema("name")
        assert stmt.name == "name"
        assert stmt.if_exists is False
        assert stmt.behavior is None

        stmt = ddl.DropSchema("name", if_exists=True, behavior="CASCADE")
        assert stmt.name == "name"
        assert stmt.if_exists is True
        assert stmt.behavior == "CASCADE"

        stmt = ddl.DropSchema("name", behavior="Restrict")
        assert stmt.name == "name"
        assert stmt.if_exists is False
        assert stmt.behavior == "RESTRICT"

        with pytest.raises(ValueError):
            _ = ddl.DropSchema("name", behavior="invalid")

    def test_unsupported(self):
        stmt = ddl.DropSchema("name")

        with pytest.raises(WriteSQLError, match="^DROP SCHEMA is not supported"):
            _ = stmt.to_sql(dialects.SQLite())

    def test_supported(self):
        stmt = ddl.DropSchema("name")
        assert stmt.to_sql(dialects.PostgreSQL()) == 'DROP SCHEMA "name"'

    def test_if_exists(self):
        stmt = ddl.DropSchema("name", if_exists=True)
        assert stmt.if_exists is True

        assert stmt.to_sql(dialects.PostgreSQL()) == 'DROP SCHEMA IF EXISTS "name"'

    def test_behavior(self):
        stmt = ddl.DropSchema("name", behavior="CASCADE")
        assert stmt.behavior == "CASCADE"

        # Unsupported
        with pytest.raises(WriteSQLError, match="CASCADE or RESTRICT behaviors in DROP SCHEMA"):
            _ = stmt.to_sql(dialects.MySQL())

        # Supported
        assert stmt.to_sql(dialects.PostgreSQL()) == 'DROP SCHEMA "name" CASCADE'

        stmt = ddl.DropSchema("name", behavior="RESTRICT")
        assert stmt.behavior == "RESTRICT"

        assert stmt.to_sql(dialects.DuckDB()) == 'DROP SCHEMA "name" RESTRICT'
