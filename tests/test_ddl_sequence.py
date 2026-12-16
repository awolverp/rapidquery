import pytest

from rapidquery import ddl, dialects, expr
from rapidquery.exceptions import WriteSQLError


class TestCreateSequenceBasics:
    def test_defaults_and_getters(self):
        stmt = ddl.CreateSequence("order_seq")
        assert isinstance(stmt, ddl.DataDefinitionLanguage)
        assert stmt.name == expr.Ident("order_seq")
        assert stmt.if_not_exists is False
        assert stmt.start_with is None
        assert stmt.increment_by is None
        assert stmt.min_value is None
        assert stmt.max_value is None
        assert stmt.cycle is None
        assert stmt.extra is None

    def test_all_arguments_and_getters(self):
        stmt = ddl.CreateSequence(
            expr.Ident("app", "order_seq"),
            if_not_exists=True,
            start_with=1000,
            increment_by=5,
            min_value=1000,
            max_value=999999,
            cycle=True,
            extra="CACHE 20",
        )
        assert stmt.name == expr.Ident("app", "order_seq")
        assert stmt.if_not_exists is True
        assert stmt.start_with == 1000
        assert stmt.increment_by == 5
        assert stmt.min_value == 1000
        assert stmt.max_value == 999999
        assert stmt.cycle is True
        assert stmt.extra == "CACHE 20"

        no_cycle = ddl.CreateSequence("seq", cycle=False, min_value=5, max_value=5)
        assert no_cycle.cycle is False
        assert no_cycle.min_value == 5
        assert no_cycle.max_value == 5

    def test_repr(self):
        minimal = ddl.CreateSequence("order_seq")
        assert repr(minimal) == 'CreateSequence(Ident("order_seq"))'

        full = ddl.CreateSequence(
            "order_seq",
            if_not_exists=True,
            start_with=1,
            increment_by=-2,
            min_value=-100,
            max_value=100,
            cycle=False,
            extra="CACHE 10",
        )
        assert repr(full) == (
            'CreateSequence(Ident("order_seq"), if_not_exists=True, start_with=1, '
            'increment_by=-2, min_value=-100, max_value=100, cycle=False, extra="CACHE 10")'
        )

        with_cycle = ddl.CreateSequence("order_seq", cycle=True)
        assert repr(with_cycle) == 'CreateSequence(Ident("order_seq"), cycle=True)'

    def test_eq_and_hash(self):
        a = ddl.CreateSequence("order_seq", start_with=1, increment_by=2, cycle=True)
        b = ddl.CreateSequence(expr.Ident("order_seq"), start_with=1, increment_by=2, cycle=True)
        c = ddl.CreateSequence("order_seq", start_with=1, increment_by=3, cycle=True)
        d = ddl.CreateSequence("order_seq", start_with=1, increment_by=2, cycle=False)
        e = ddl.CreateSequence("order_seq", if_not_exists=True, start_with=1, increment_by=2, cycle=True)
        f = ddl.CreateSequence("order_seq", start_with=1, increment_by=2, cycle=True, extra="CACHE 5")

        assert a == b
        assert hash(a) == hash(b)
        assert a != c
        assert a != d
        assert a != e
        assert a != f
        assert a != "order_seq"
        assert len({a, b, c, d, e, f}) == 5

    def test_validation_errors(self):
        with pytest.raises(ValueError, match="increment_by cannot be zero"):
            _ = ddl.CreateSequence("seq", increment_by=0)

        with pytest.raises(ValueError, match="min_value cannot be greater than max_value"):
            _ = ddl.CreateSequence("seq", min_value=10, max_value=5)

        with pytest.raises(ValueError):
            _ = ddl.CreateSequence("")


class TestCreateSequenceSQL:
    def test_minimal_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.CreateSequence("order_seq")

        if isinstance(dialect, (dialects.PostgreSQL, dialects.DuckDB, dialects.Oracle)):
            assert stmt.to_sql(dialect) == 'CREATE SEQUENCE "order_seq"'
        elif isinstance(dialect, dialects.MsSQL):
            assert stmt.to_sql(dialect) == "CREATE SEQUENCE [order_seq]"
        else:
            with pytest.raises(WriteSQLError, match="CREATE SEQUENCE is not supported"):
                _ = stmt.to_sql(dialect)

    def test_full_options_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.CreateSequence(
            expr.Ident("app", "order_seq"),
            if_not_exists=True,
            start_with=1000,
            increment_by=5,
            min_value=1000,
            max_value=999999,
            cycle=True,
        )

        if isinstance(dialect, (dialects.PostgreSQL, dialects.DuckDB, dialects.Oracle)):
            assert stmt.to_sql(dialect) == (
                'CREATE SEQUENCE IF NOT EXISTS "app"."order_seq" '
                "START WITH 1000 INCREMENT BY 5 MINVALUE 1000 MAXVALUE 999999 CYCLE"
            )
        elif isinstance(dialect, dialects.MsSQL):
            assert stmt.to_sql(dialect) == (
                "IF OBJECT_ID(N'app.order_seq', 'SO') IS NULL BEGIN "
                "CREATE SEQUENCE [app].[order_seq] START WITH 1000 INCREMENT BY 5 MINVALUE 1000 MAXVALUE 999999 CYCLE; END;"
            )
        else:
            with pytest.raises(WriteSQLError, match="CREATE SEQUENCE is not supported"):
                _ = stmt.to_sql(dialect)

    def test_no_cycle_keyword_spacing_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.CreateSequence("order_seq", cycle=False)

        if isinstance(dialect, (dialects.PostgreSQL, dialects.DuckDB)):
            assert stmt.to_sql(dialect) == 'CREATE SEQUENCE "order_seq" NO CYCLE'
        elif isinstance(dialect, dialects.Oracle):
            assert stmt.to_sql(dialect) == 'CREATE SEQUENCE "order_seq" NOCYCLE'
        elif isinstance(dialect, dialects.MsSQL):
            assert stmt.to_sql(dialect) == "CREATE SEQUENCE [order_seq] NO CYCLE"
        else:
            with pytest.raises(WriteSQLError, match="CREATE SEQUENCE is not supported"):
                _ = stmt.to_sql(dialect)

    def test_negative_values_and_descending_sequence(self):
        stmt = ddl.CreateSequence(
            "desc_seq",
            start_with=0,
            increment_by=-1,
            min_value=-100,
            max_value=0,
            cycle=False,
        )
        assert (
            stmt.to_sql(dialects.PostgreSQL())
            == 'CREATE SEQUENCE "desc_seq" START WITH 0 INCREMENT BY -1 MINVALUE -100 MAXVALUE 0 NO CYCLE'
        )
        assert (
            stmt.to_sql(dialects.DuckDB())
            == 'CREATE SEQUENCE "desc_seq" START WITH 0 INCREMENT BY -1 MINVALUE -100 MAXVALUE 0 NO CYCLE'
        )
        assert (
            stmt.to_sql(dialects.Oracle())
            == 'CREATE SEQUENCE "desc_seq" START WITH 0 INCREMENT BY -1 MINVALUE -100 MAXVALUE 0 NOCYCLE'
        )
        assert (
            stmt.to_sql(dialects.MsSQL())
            == "CREATE SEQUENCE [desc_seq] START WITH 0 INCREMENT BY -1 MINVALUE -100 MAXVALUE 0 NO CYCLE"
        )

    def test_mssql_if_not_exists_quoting_and_asterisk(self):
        quoted = ddl.CreateSequence("o'reilly", if_not_exists=True)
        assert (
            quoted.to_sql(dialects.MsSQL())
            == "IF OBJECT_ID(N'o''reilly', 'SO') IS NULL BEGIN CREATE SEQUENCE [o'reilly]; END;"
        )

        unquoted = ddl.CreateSequence(expr.Ident(expr.Unquote("dbo"), "order_seq"), if_not_exists=True)
        assert (
            unquoted.to_sql(dialects.MsSQL())
            == "IF OBJECT_ID(N'dbo.order_seq', 'SO') IS NULL BEGIN CREATE SEQUENCE dbo.[order_seq]; END;"
        )

        bad = ddl.CreateSequence(expr.Ident("app", expr.Asterisk), if_not_exists=True)
        with pytest.raises(WriteSQLError, match="invalid sequence name"):
            _ = bad.to_sql(dialects.MsSQL())

    def test_extra_all_dialects(self):
        stmt = ddl.CreateSequence("order_seq", if_not_exists=True, start_with=10, extra="CACHE 20")
        assert stmt.to_sql(dialects.PostgreSQL()) == (
            'CREATE SEQUENCE IF NOT EXISTS "order_seq" START WITH 10 CACHE 20'
        )
        assert stmt.to_sql(dialects.Oracle()) == 'CREATE SEQUENCE IF NOT EXISTS "order_seq" START WITH 10 CACHE 20'
        assert stmt.to_sql(dialects.MsSQL()) == (
            "IF OBJECT_ID(N'order_seq', 'SO') IS NULL BEGIN CREATE SEQUENCE [order_seq] START WITH 10 CACHE 20; END;"
        )


class TestDropSequence:
    def test_defaults_and_getters(self):
        stmt = ddl.DropSequence("order_seq")
        assert isinstance(stmt, ddl.DataDefinitionLanguage)
        assert stmt.name == expr.Ident("order_seq")
        assert stmt.if_exists is False

        qualified = ddl.DropSequence(expr.Ident("app", "order_seq"), if_exists=True)
        assert qualified.name == expr.Ident("app", "order_seq")
        assert qualified.if_exists is True

    def test_validation_and_signature(self):
        with pytest.raises(ValueError):
            _ = ddl.DropSequence("")

        with pytest.raises(TypeError):
            _ = ddl.DropSequence(["app", "order_seq"])  # type: ignore[arg-type]

        with pytest.raises(TypeError):
            _ = ddl.DropSequence("order_seq", True)  # type: ignore[misc]

    def test_eq_hash_and_repr(self):
        a = ddl.DropSequence("order_seq")
        b = ddl.DropSequence(expr.Ident("order_seq"))
        c = ddl.DropSequence("order_seq", if_exists=True)
        d = ddl.DropSequence("other_seq")

        assert a == b
        assert hash(a) == hash(b)
        assert a != c
        assert a != d
        assert a != "order_seq"
        assert len({a, b, c, d}) == 3

        assert repr(a) == 'DropSequence(Ident("order_seq"))'
        assert repr(c) == 'DropSequence(Ident("order_seq"), if_exists=True)'

    def test_to_sql_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.DropSequence("order_seq")
        stmt_if_exists = ddl.DropSequence(expr.Ident("app", "order_seq"), if_exists=True)

        if isinstance(dialect, (dialects.PostgreSQL, dialects.DuckDB, dialects.Oracle)):
            assert stmt.to_sql(dialect) == 'DROP SEQUENCE "order_seq"'
            assert stmt_if_exists.to_sql(dialect) == 'DROP SEQUENCE IF EXISTS "app"."order_seq"'
        elif isinstance(dialect, dialects.MsSQL):
            assert stmt.to_sql(dialect) == "DROP SEQUENCE [order_seq]"
            assert stmt_if_exists.to_sql(dialect) == "DROP SEQUENCE IF EXISTS [app].[order_seq]"
        else:
            with pytest.raises(WriteSQLError, match="DROP SEQUENCE is not supported"):
                _ = stmt.to_sql(dialect)
            with pytest.raises(WriteSQLError, match="DROP SEQUENCE is not supported"):
                _ = stmt_if_exists.to_sql(dialect)

    def test_three_part_name(self):
        stmt = ddl.DropSequence(expr.Ident("db", "dbo", "order_seq"), if_exists=True)
        assert stmt.to_sql(dialects.MsSQL()) == "DROP SEQUENCE IF EXISTS [db].[dbo].[order_seq]"
        assert stmt.to_sql(dialects.DuckDB()) == 'DROP SEQUENCE IF EXISTS "db"."dbo"."order_seq"'


class TestAlterSequenceBasics:
    def test_getters_and_defaults(self):
        stmt = ddl.AlterSequence("order_seq", increment_by=5)
        assert isinstance(stmt, ddl.DataDefinitionLanguage)
        assert stmt.name == expr.Ident("order_seq")
        assert stmt.if_exists is False
        assert stmt.start_with is None
        assert stmt.increment_by == 5
        assert stmt.min_value is None
        assert stmt.max_value is None
        assert stmt.cycle is None
        assert stmt.extra is None

        full = ddl.AlterSequence(
            expr.Ident("app", "order_seq"),
            if_exists=True,
            start_with=500,
            increment_by=5,
            min_value=1,
            max_value=10000,
            cycle=True,
            extra="CACHE 20",
        )
        assert full.name == expr.Ident("app", "order_seq")
        assert full.if_exists is True
        assert full.start_with == 500
        assert full.increment_by == 5
        assert full.min_value == 1
        assert full.max_value == 10000
        assert full.cycle is True
        assert full.extra == "CACHE 20"

    def test_repr_eq_and_hash(self):
        a = ddl.AlterSequence("order_seq", start_with=500, increment_by=5)
        b = ddl.AlterSequence(expr.Ident("order_seq"), start_with=500, increment_by=5)
        c = ddl.AlterSequence("order_seq", if_exists=True, start_with=500, increment_by=5)
        d = ddl.AlterSequence("order_seq", extra="RESTART")

        assert a == b
        assert hash(a) == hash(b)
        assert a != c
        assert a != d
        assert a != "order_seq"
        assert len({a, b, c, d}) == 3

        assert repr(a) == 'AlterSequence(Ident("order_seq"), start_with=500, increment_by=5)'
        full = ddl.AlterSequence(
            "order_seq",
            if_exists=True,
            start_with=0,
            increment_by=-1,
            min_value=-100,
            max_value=0,
            cycle=False,
            extra="NOCACHE",
        )
        assert repr(full) == (
            'AlterSequence(Ident("order_seq"), if_exists=True, start_with=0, '
            'increment_by=-1, min_value=-100, max_value=0, cycle=False, extra="NOCACHE")'
        )

    def test_validation_errors(self):
        with pytest.raises(ValueError, match="at least one sequence option"):
            _ = ddl.AlterSequence("order_seq")

        with pytest.raises(ValueError, match="at least one sequence option"):
            _ = ddl.AlterSequence("order_seq", if_exists=True)

        with pytest.raises(ValueError, match="increment_by cannot be zero"):
            _ = ddl.AlterSequence("order_seq", increment_by=0)

        with pytest.raises(ValueError, match="min_value cannot be greater than max_value"):
            _ = ddl.AlterSequence("order_seq", min_value=10, max_value=5)

        with pytest.raises(ValueError):
            _ = ddl.AlterSequence("", increment_by=1)

        with pytest.raises(TypeError):
            _ = ddl.AlterSequence("order_seq", True)  # type: ignore[misc]


class TestAlterSequenceSQL:
    def test_full_options_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.AlterSequence(
            expr.Ident("app", "order_seq"),
            if_exists=True,
            start_with=500,
            increment_by=5,
            min_value=1,
            max_value=10000,
            cycle=True,
            extra="CACHE 20",
        )

        if isinstance(dialect, dialects.PostgreSQL):
            assert stmt.to_sql(dialect) == (
                'ALTER SEQUENCE IF EXISTS "app"."order_seq" '
                "INCREMENT BY 5 MINVALUE 1 MAXVALUE 10000 CYCLE RESTART WITH 500 CACHE 20"
            )
        elif isinstance(dialect, dialects.Oracle):
            assert stmt.to_sql(dialect) == (
                'ALTER SEQUENCE IF EXISTS "app"."order_seq" '
                "INCREMENT BY 5 MINVALUE 1 MAXVALUE 10000 CYCLE RESTART START WITH 500 CACHE 20"
            )
        elif isinstance(dialect, dialects.MsSQL):
            assert stmt.to_sql(dialect) == (
                "IF OBJECT_ID(N'app.order_seq', 'SO') IS NOT NULL BEGIN "
                "ALTER SEQUENCE [app].[order_seq] "
                "INCREMENT BY 5 MINVALUE 1 MAXVALUE 10000 CYCLE RESTART WITH 500 CACHE 20; END;"
            )
        else:
            with pytest.raises(WriteSQLError, match="ALTER SEQUENCE is not supported"):
                _ = stmt.to_sql(dialect)

    def test_without_if_exists_and_no_cycle_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.AlterSequence("order_seq", cycle=False, extra="RESTART")

        if isinstance(dialect, dialects.PostgreSQL):
            assert stmt.to_sql(dialect) == 'ALTER SEQUENCE "order_seq" NO CYCLE RESTART'
        elif isinstance(dialect, dialects.Oracle):
            assert stmt.to_sql(dialect) == 'ALTER SEQUENCE "order_seq" NOCYCLE RESTART'
        elif isinstance(dialect, dialects.MsSQL):
            assert stmt.to_sql(dialect) == "ALTER SEQUENCE [order_seq] NO CYCLE RESTART"
        else:
            with pytest.raises(WriteSQLError, match="ALTER SEQUENCE is not supported"):
                _ = stmt.to_sql(dialect)

    def test_restart_with_zero_and_negative_values(self):
        stmt = ddl.AlterSequence(
            "desc_seq",
            start_with=0,
            increment_by=-1,
            min_value=-100,
            max_value=0,
            cycle=False,
        )
        assert stmt.to_sql(dialects.PostgreSQL()) == (
            'ALTER SEQUENCE "desc_seq" INCREMENT BY -1 MINVALUE -100 MAXVALUE 0 NO CYCLE RESTART WITH 0'
        )
        assert stmt.to_sql(dialects.Oracle()) == (
            'ALTER SEQUENCE "desc_seq" INCREMENT BY -1 MINVALUE -100 MAXVALUE 0 NOCYCLE RESTART START WITH 0'
        )
        assert stmt.to_sql(dialects.MsSQL()) == (
            "ALTER SEQUENCE [desc_seq] INCREMENT BY -1 MINVALUE -100 MAXVALUE 0 NO CYCLE RESTART WITH 0"
        )

    def test_mssql_if_exists_quoting_and_asterisk(self):
        quoted = ddl.AlterSequence("o'reilly", if_exists=True, start_with=1)
        assert quoted.to_sql(dialects.MsSQL()) == (
            "IF OBJECT_ID(N'o''reilly', 'SO') IS NOT NULL BEGIN ALTER SEQUENCE [o'reilly] RESTART WITH 1; END;"
        )

        bad = ddl.AlterSequence(expr.Ident("app", expr.Asterisk), if_exists=True, start_with=1)
        with pytest.raises(WriteSQLError, match="invalid sequence name"):
            _ = bad.to_sql(dialects.MsSQL())
