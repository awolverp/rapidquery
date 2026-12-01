import pytest

from rapidquery import dialects, expr
from rapidquery.exceptions import WriteSQLError


def _assert_binary(node: expr.Expr, operator: str, left: expr.Expr, right: expr.Expr) -> None:
    assert isinstance(node, expr.Binary)
    assert node.get_operator() == operator
    assert node.get_left() == left
    assert node.get_right() == right


class TestExpr:
    def test_cannot_instantiate_base(self):
        with pytest.raises(TypeError):
            expr.Expr()

    def test_render_succeeds_on_every_dialect(self, dialect: dialects.Dialect):
        e = expr.Binary(expr.Ident("id"), ">", 10)
        sql = e.to_sql(dialect)
        assert "id" in sql
        assert ">" in sql
        assert "10" in sql


class TestTuple:
    def test_new(self):
        tpl = expr.Tuple(1, 2, "A")
        for a, b in zip(tpl.get_items(), (expr.Value(1), expr.Value(2), expr.Value("A")), strict=True):
            assert a == b

        tpl = expr.Tuple(1, 2, expr.Ident("A"))
        for a, b in zip(tpl.get_items(), (expr.Value(1), expr.Value(2), expr.Ident("A")), strict=True):
            assert a == b

        empty = expr.Tuple()
        assert empty.get_items() == ()

    @pytest.mark.parametrize(
        ("d", "tpl", "expected"),
        [
            (dialects.DuckDB(), expr.Tuple(1, 2, 3), "(1, 2, 3)"),
            (dialects.MsSQL(), expr.Tuple(1, 2, 3), "(1, 2, 3)"),
            (dialects.MySQL(), expr.Tuple(1, 2, 3), "(1, 2, 3)"),
            (dialects.Oracle(), expr.Tuple(1, 2, 3), "(1, 2, 3)"),
            (dialects.PostgreSQL(), expr.Tuple(1, 2, 3), "(1, 2, 3)"),
            (dialects.SQLite(), expr.Tuple(1, 2, 3), "(1, 2, 3)"),
        ],
    )
    def test_valid_to_sql(self, d: dialects.Dialect, tpl: expr.Tuple, expected: str):
        assert tpl.to_sql(d) == expected


class TestUnary:
    def test_new(self):
        un = expr.Unary("nOt", 1)
        assert un.get_expr() == expr.Value(1)
        assert un.get_operator() == "NOT"

        un = expr.Unary("!", 1)
        assert un.get_operator() == "NOT"

        un = expr.Unary("-", 1)
        assert un.get_operator() == "-"

        un = expr.Unary("+", expr.Ident("id"))
        assert un.get_operator() == "+"
        assert un.get_expr() == expr.Ident("id")

        un = expr.Unary("~", 1)
        assert un.get_operator() == "~"

        for token in (
            "@-@",
            "@@",
            "#",
            "@",
            "||/",
            "!!",
            "|/",
            "?-",
            "?|",
            "bang",
        ):
            with pytest.raises(ValueError, match=r"invalid value"):
                expr.Unary(token, 1)

    def test_to_sql(self):
        un = expr.Unary("-", expr.Function("now"))
        assert un.to_sql(dialects.PostgreSQL()) == '-"now"()'

        assert expr.Unary("NOT", 1).to_sql(dialects.PostgreSQL()) == "NOT 1"
        assert expr.Unary("NOT", expr.Ident("id")).to_sql(dialects.PostgreSQL()) == 'NOT "id"'
        assert expr.Unary("+", 1).to_sql(dialects.PostgreSQL()) == "+1"
        assert expr.Unary("~", expr.Ident("id")).to_sql(dialects.PostgreSQL()) == '~"id"'
        assert expr.Unary("-", expr.Unary("-", 1)).to_sql(dialects.PostgreSQL()) == "-(-1)"
        assert expr.Unary("NOT", expr.Unary("NOT", 1)).to_sql(dialects.PostgreSQL()) == "NOT (NOT 1)"
        assert expr.Unary("-", expr.Binary(1, "+", 2)).to_sql(dialects.PostgreSQL()) == "-(1 + 2)"

        sql, params = expr.Unary("-", 1).prepare(dialects.PostgreSQL())
        assert sql == "-$1"
        assert params == (1,)


class TestFunction:
    def test_new(self):
        fn = expr.Function("now")
        assert fn.get_name() == expr.Ident("now")
        assert fn.get_distinct() is False
        assert fn.get_args() == ()
        assert fn.get_filter() is None
        assert fn.get_null_treatment() is None

        fn = expr.Function("example").filter(expr.Binary(1, ">", 2))
        assert fn.get_name() == expr.Ident("example")
        assert fn.get_distinct() is False
        assert fn.get_args() == ()
        assert isinstance(fn.get_filter(), expr.Binary)

        fn = expr.Function("count", expr.Ident("id"), distinct=False).filter(expr.Binary(1, ">", 2))
        assert fn.get_name() == expr.Ident("count")
        assert fn.get_distinct() is False
        assert fn.get_args() == (expr.Ident("id"),)
        assert isinstance(fn.get_filter(), expr.Binary)

        fn = expr.Function(expr.Unquote("NOW"))
        assert fn.get_name() == expr.Ident(expr.Unquote("NOW"))

        fn = expr.Function("schema.fn")
        assert fn.get_name() == expr.Ident("schema", "fn")

        bare = expr.Function("now")
        with_arg = expr.Function("now", 1)
        assert with_arg is not bare
        assert with_arg.get_args() == (expr.Value(1),)
        assert bare.get_args() == ()

    def test_to_sql(self):
        pg = dialects.PostgreSQL()
        oracle = dialects.Oracle()
        duckdb = dialects.DuckDB()

        assert expr.Function("current_timestamp").to_sql(pg) == '"current_timestamp"()'
        assert expr.Function(expr.Unquote("CURRENT_TIMESTAMP")).to_sql(pg) == "CURRENT_TIMESTAMP()"
        assert expr.Function(expr.Unquote("NOW")).to_sql(pg) == "NOW()"

        fn = expr.Function("count", expr.Asterisk).filter(expr.Binary(expr.Ident("status"), "=", "completed"))
        assert fn.to_sql(pg) == '"count"(*) FILTER (WHERE "status" = E\'completed\')'

        fn = expr.Function("count", expr.Ident("id"), distinct=False).filter(
            expr.Binary(expr.Ident("status"), "=", "completed")
        )
        assert fn.to_sql(pg) == '"count"("id") FILTER (WHERE "status" = E\'completed\')'

        fn = expr.Function("count", expr.Ident("id"), distinct=True).filter(
            expr.Binary(expr.Ident("status"), "=", "completed")
        )
        assert fn.to_sql(pg) == '"count"(DISTINCT "id") FILTER (WHERE "status" = E\'completed\')'

        assert expr.Function("now", distinct=True).to_sql(pg) == '"now"()'
        assert expr.Function("custom", 1, 2, expr.Ident("id"), distinct=True).to_sql(pg) == (
            '"custom"(DISTINCT 1, 2, "id")'
        )

        fn = expr.Function("lag", expr.Ident("x")).ignore_nulls()
        assert fn.to_sql(oracle) == '"lag"("x") IGNORE NULLS'
        assert fn.to_sql(duckdb) == '"lag"("x" IGNORE NULLS)'
        assert fn.get_null_treatment() == "IGNORE NULLS"

        with pytest.raises(WriteSQLError):
            fn.to_sql(pg)

        fn = expr.Function("lag", expr.Ident("x")).respect_nulls()
        assert fn.to_sql(oracle) == '"lag"("x") RESPECT NULLS'
        assert fn.to_sql(duckdb) == '"lag"("x" RESPECT NULLS)'
        assert fn.get_null_treatment() == "RESPECT NULLS"

        fn = expr.Function("lag").ignore_nulls()
        assert fn.to_sql(oracle) == '"lag"() IGNORE NULLS'

        completed = expr.Binary(expr.Ident("status"), "=", "completed")
        fn = expr.Function("count", expr.Ident("id")).ignore_nulls().filter(completed)
        assert fn.to_sql(oracle) == '"count"("id") FILTER (WHERE "status" = \'completed\') IGNORE NULLS'

    def test_edge_cases(self):
        pg = dialects.PostgreSQL()
        oracle = dialects.Oracle()

        with pytest.raises(TypeError):
            expr.Function(1)  # pyright: ignore[reportArgumentType]

        with pytest.raises(ValueError, match="empty"):
            expr.Function("")

        expr.Function("now").filter(expr.Ident("x"))
        expr.Function("now").filter(1)

        fn = expr.Function("f", "id")
        assert fn.get_args() == (expr.Value("id"),)
        assert fn.to_sql(pg) == "\"f\"(E'id')"

        fn = expr.Function(expr.Ident("schema.fn"))
        assert fn.get_name() == expr.Ident("schema.fn")
        assert fn.to_sql(pg) == '"schema.fn"()'

        first = expr.Function("f", 1)
        second = expr.Function("f", 2, 3)
        assert first.get_args() == (expr.Value(1),)
        assert second.get_args() == (expr.Value(2), expr.Value(3))

        filtered = expr.Function("f").filter(expr.Binary(1, ">", 0))
        replaced = filtered.filter(expr.Binary(2, ">", 0))
        assert filtered.to_sql(pg) == '"f"() FILTER (WHERE 1 > 0)'
        assert replaced.to_sql(pg) == '"f"() FILTER (WHERE 2 > 0)'

        ignored = expr.Function("lag", expr.Ident("x")).ignore_nulls()
        respected = ignored.respect_nulls()
        assert ignored.get_null_treatment() == "IGNORE NULLS"
        assert respected.get_null_treatment() == "RESPECT NULLS"
        assert ignored.to_sql(oracle) == '"lag"("x") IGNORE NULLS'
        assert respected.to_sql(oracle) == '"lag"("x") RESPECT NULLS'

        fn = expr.Function("count", 1).filter(expr.Binary(expr.Ident("x"), ">", 2))
        sql, params = fn.prepare(pg)
        assert sql == '"count"($1) FILTER (WHERE "x" > $2)'
        assert params == (1, 2)

        assert repr(expr.Function("lag", expr.Ident("x")).ignore_nulls()) == (
            'Function(Ident("lag"), Ident("x")).ignore_nulls()'
        )


class TestBinary:
    def test_new(self):
        bin_expr = expr.Binary(expr.Ident("id"), ">", 10)
        assert bin_expr.get_left() == expr.Ident("id")
        assert bin_expr.get_operator() == ">"
        assert bin_expr.get_right() == expr.Value(10)

        bin_expr = expr.Binary("str", "-custom-", 10)
        assert bin_expr.get_left() == expr.Value("str")
        assert bin_expr.get_operator() == "-custom-"
        assert bin_expr.get_right() == expr.Value(10)

        bin_expr = expr.Binary(1, "!=", 2)
        assert bin_expr.get_operator() == "<>"

        bin_expr = expr.Binary(1, "and", 2)
        assert bin_expr.get_operator() == "AND"
        bin_expr = expr.Binary(1, "Or", 2)
        assert bin_expr.get_operator() == "OR"
        bin_expr = expr.Binary(1, "xor", 2)
        assert bin_expr.get_operator() == "xor"

    def test_to_sql(self):
        pg = dialects.PostgreSQL()
        sqlite = dialects.SQLite()
        mssql = dialects.MsSQL()
        mysql = dialects.MySQL()
        duckdb = dialects.DuckDB()
        oracle = dialects.Oracle()

        bin_expr = expr.Binary(expr.Ident("id"), ">", 10)
        assert bin_expr.to_sql(pg) == '"id" > 10'

        bin_expr = expr.Binary("str", "-custom-", 10)
        assert bin_expr.to_sql(pg) == "E'str' -custom- 10"

        bin_expr = expr.Binary(expr.Ident("id"), ">", expr.Binary(456, "&", 10))
        assert bin_expr.to_sql(pg) == '"id" > 456 & 10'

        bin_expr = expr.Binary(expr.Ident("id"), ">", expr.Binary(456, "CusTom", 10))
        assert bin_expr.to_sql(pg) == '"id" > (456 CusTom 10)'

        bin_expr = expr.Binary(expr.Ident("id"), ">", expr.Binary(456, "<", 10))
        assert bin_expr.to_sql(pg) == '"id" > (456 < 10)'

        assert expr.Binary(1, "!=", 2).to_sql(pg) == "1 <> 2"
        assert expr.Binary(1, "AND", 2).to_sql(pg) == "1 AND 2"
        assert expr.Binary(expr.Binary(1, "+", 2), "AND", 3).to_sql(pg) == "1 + 2 AND 3"
        assert expr.Binary(1, "+", expr.Binary(2, "AND", 3)).to_sql(pg) == "1 + (2 AND 3)"

        sql, params = expr.Binary(expr.Ident("id"), ">", 10).prepare(pg)
        assert sql == '"id" > $1'
        assert params == (10,)

        concat = expr.Binary(1, "||", expr.Binary(2, "+", 3))
        assert concat.to_sql(pg) == "1 || 2 + 3"
        assert concat.to_sql(sqlite) == "1 || 2 + 3"
        assert concat.to_sql(mssql) == "1 + 2 + 3"
        assert concat.to_sql(mysql) == "CONCAT(1,2 + 3)"
        assert expr.Binary(expr.Binary(1, "||", 2), "||", 3).to_sql(mysql) == "CONCAT(CONCAT(1,2),3)"

        assert expr.Binary(1, "^", 2).to_sql(pg) == "1 # 2"
        assert expr.Binary(1, "^", 2).to_sql(duckdb) == "XOR(1,2)"
        assert expr.Binary(1, "^", 2).to_sql(mysql) == "1 ^ 2"

        with pytest.raises(WriteSQLError):
            expr.Binary(1, "^", 2).to_sql(sqlite)

        assert expr.Binary(5, "%", 2).to_sql(oracle) == "MOD(5,2)"
        assert expr.Binary(5, "%", 2).to_sql(pg) == "5 % 2"

    def test_repr(self):
        assert (
            repr(expr.Binary(expr.Ident("id"), ">", 10)) == 'Binary(Ident("id"), ">", Value(10, IntegerSerializer()))'
        )


class TestIsEqual:
    def test_new(self):
        is_ = expr.IsEqual(expr.Ident("id"), "null")
        assert is_.get_expr() == expr.Ident("id")
        assert is_.get_kind() == "NULL"
        assert is_.get_negated() is False

        with pytest.raises(ValueError, match="invalid value"):
            expr.IsEqual(expr.Ident("id"), "MAYBE")

    def test_to_sql(self):
        pg = dialects.PostgreSQL()

        is_ = expr.IsEqual(expr.Ident("id"), "NUll")
        assert is_.to_sql(pg) == '"id" IS NULL'

        is_ = expr.IsEqual(expr.Ident("id"), "FalSE")
        assert is_.to_sql(pg) == '"id" IS FALSE'

        is_ = expr.IsEqual(expr.Ident("id"), "tRuE")
        assert is_.to_sql(pg) == '"id" IS TRUE'

        sql, params = expr.IsEqual(expr.Ident("id"), "NULL").prepare(pg)
        assert sql == '"id" IS NULL'
        assert params == ()

        sql, params = expr.IsEqual(1, "TRUE").prepare(pg)
        assert sql == "$1 IS TRUE"
        assert params == (1,)

    def test_repr(self):
        assert repr(expr.IsEqual(expr.Ident("id"), "NULL")) == 'IsEqual(Ident("id"), "NULL")'
        assert repr(expr.IsEqual(expr.Ident("id"), "NULL", negated=True)) == (
            'IsEqual(Ident("id"), "NULL", negated=True)'
        )


class TestIsDistinctFrom:
    def test_new(self):
        idf = expr.IsDistinctFrom(2, 3)
        assert idf.get_left() == expr.Value(2)
        assert idf.get_right() == expr.Value(3)
        assert idf.get_negated() is False

        idf = expr.IsDistinctFrom("A", "B")
        assert idf.get_left() == expr.Value("A")
        assert idf.get_right() == expr.Value("B")
        assert idf.get_negated() is False

        idf = expr.IsDistinctFrom(expr.Ident("id"), 10, negated=True)
        assert idf.get_left() == expr.Ident("id")
        assert idf.get_right() == expr.Value(10)
        assert idf.get_negated() is True

        idf = expr.IsDistinctFrom(expr.Ident("a"), expr.Ident("b"))
        assert idf.get_left() == expr.Ident("a")
        assert idf.get_right() == expr.Ident("b")

    def test_to_sql(self):
        pg = dialects.PostgreSQL()
        mysql = dialects.MySQL()
        oracle = dialects.Oracle()

        idf = expr.IsDistinctFrom(2, 3)
        assert idf.to_sql(pg) == "2 IS DISTINCT FROM 3"

        idf = expr.IsDistinctFrom(expr.Ident("id"), 10, negated=True)
        assert idf.to_sql(pg) == '"id" IS NOT DISTINCT FROM 10'

        sql, params = idf.prepare(pg)
        assert sql == '"id" IS NOT DISTINCT FROM $1'
        assert params == (10,)

        assert expr.IsDistinctFrom(expr.Ident("a"), expr.Ident("b")).to_sql(pg) == '"a" IS DISTINCT FROM "b"'

        assert expr.IsDistinctFrom(1, 2).to_sql(mysql) == "NOT (1 <=> 2)"
        assert expr.IsDistinctFrom(1, 2, negated=True).to_sql(mysql) == "1 <=> 2"

        with pytest.raises(WriteSQLError):
            expr.IsDistinctFrom(1, 2).to_sql(oracle)


class TestIsIn:
    def test_new(self):
        lst = expr.IsIn(expr.Ident("id"), [1, 2, 3])
        assert lst.get_expr() == expr.Ident("id")
        assert lst.get_list() == expr.Tuple(1, 2, 3)
        assert lst.get_negated() is False

        lst = expr.IsIn("A", [1, expr.Ident("id"), 3], negated=True)
        assert lst.get_expr() == expr.Value("A")
        assert lst.get_list() == expr.Tuple(1, expr.Ident("id"), 3)
        assert lst.get_negated() is True

        lst = expr.IsIn(expr.Ident("id"), [])
        assert lst.get_list() == expr.Tuple()

    def test_to_sql(self):
        pg = dialects.PostgreSQL()
        mysql = dialects.MySQL()
        mssql = dialects.MsSQL()

        lst = expr.IsIn(expr.Ident("id"), [1, 2, 3])
        assert lst.to_sql(pg) == '("id" IN (1, 2, 3))'

        sql, params = lst.prepare(pg)
        assert sql == '("id" IN ($1, $2, $3))'
        assert params == (1, 2, 3)

        assert expr.IsIn(expr.Ident("id"), []).to_sql(pg) == "1 = 0"
        assert expr.IsIn(expr.Ident("id"), [], negated=True).to_sql(pg) == "1 = 1"
        assert expr.IsIn(expr.Ident("id"), [], negated=True).to_sql(mysql) == "1 = 1"
        assert expr.IsIn(expr.Ident("id"), [1], negated=True).to_sql(pg) == '("id" NOT IN (1))'
        assert expr.IsIn(expr.Ident("id"), [1, 2]).to_sql(mssql) == "([id] IN (1, 2))"
        assert (
            expr.Binary(
                expr.IsIn(expr.Ident("id"), [1]),
                "OR",
                expr.IsIn(expr.Ident("id"), [2]),
            ).to_sql(mssql)
            == "([id] IN (1)) OR ([id] IN (2))"
        )


class TestBetween:
    def test_new(self):
        bw = expr.Between(expr.Ident("id"), 0, 10)
        assert bw.get_expr() == expr.Ident("id")
        assert bw.get_low() == expr.Value(0)
        assert bw.get_high() == expr.Value(10)
        assert bw.get_negated() is False

        bw = expr.Between(expr.Ident("id"), expr.Binary(expr.Ident("old"), "|", 0), 10, negated=True)
        assert bw.get_expr() == expr.Ident("id")
        assert isinstance(bw.get_low(), expr.Binary)
        assert bw.get_high() == expr.Value(10)
        assert bw.get_negated() is True

    def test_to_sql(self):
        pg = dialects.PostgreSQL()
        mssql = dialects.MsSQL()

        bw = expr.Between(expr.Ident("id"), expr.Binary(expr.Ident("old"), "|", 0), 10, negated=True)
        assert bw.to_sql(pg) == '("id" NOT BETWEEN "old" | 0 AND 10)'

        bw = expr.Between(expr.Ident("id"), 1, 10)
        assert expr.Between(expr.Ident("id"), 1, 10, negated=True).to_sql(mssql) == "([id] NOT BETWEEN 1 AND 10)"
        assert bw.to_sql(pg) == '("id" BETWEEN 1 AND 10)'

        bw = expr.Between(expr.Ident("id"), expr.Binary(1, "AND", 2), 10)
        assert bw.to_sql(pg) == '("id" BETWEEN (1 AND 2) AND 10)'

        sql, params = expr.Between(expr.Ident("id"), 1, 10).prepare(pg)
        assert sql == '("id" BETWEEN $1 AND $2)'
        assert params == (1, 10)


class TestLike:
    def test_new(self):
        like = expr.Like(expr.Ident("name"), "%a%")
        assert like.get_expr() == expr.Ident("name")
        assert like.get_pattern() == expr.Value("%a%")
        assert like.get_case_insensitive() is False
        assert like.get_negated() is False
        assert like.get_escape() is None

        like = expr.Like(
            expr.Ident("name"),
            expr.Ident("pattern"),
            case_insensitive=True,
            negated=True,
            escape="!",
        )
        assert like.get_expr() == expr.Ident("name")
        assert like.get_pattern() == expr.Ident("pattern")
        assert like.get_case_insensitive() is True
        assert like.get_negated() is True
        assert like.get_escape() == "!"

        any_like = expr.Like(expr.Ident("name"), ["%a%", "%b%"])
        assert any_like.get_pattern() == (expr.Value("%a%"), expr.Value("%b%"))

        one_any = expr.Like(expr.Ident("name"), ["%a%"])
        assert one_any.get_pattern() == expr.Value("%a%")

        tup = expr.Like(expr.Ident("name"), ("%a%", expr.Ident("p")))
        assert tup.get_pattern() == (expr.Value("%a%"), expr.Ident("p"))

        with pytest.raises(ValueError, match="At least one pattern"):
            expr.Like(expr.Ident("name"), [])

        with pytest.raises((TypeError, ValueError)):
            expr.Like(expr.Ident("n"), "p", escape="ab")

    def test_to_sql(self):
        pg = dialects.PostgreSQL()
        sqlite = dialects.SQLite()

        like = expr.Like(expr.Ident("name"), "%a%")
        assert like.to_sql(pg) == "\"name\" LIKE E'%a%'"

        assert expr.Like(expr.Ident("name"), "%a%", case_insensitive=True).to_sql(pg) == "\"name\" ILIKE E'%a%'"
        assert expr.Like(expr.Ident("name"), "%a%", negated=True).to_sql(pg) == "\"name\" NOT LIKE E'%a%'"
        assert expr.Like(expr.Ident("name"), "%a%", escape="!").to_sql(pg) == "\"name\" LIKE E'%a%' ESCAPE E'!'"

        sql, params = expr.Like(expr.Ident("name"), "%a%").prepare(pg)
        assert sql == '"name" LIKE $1'
        assert params == ("%a%",)

        any_like = expr.Like(expr.Ident("name"), ["%a%", "%b%"])
        assert any_like.to_sql(pg) == "\"name\" LIKE ANY (ARRAY[E'%a%', E'%b%'])"
        assert any_like.to_sql(sqlite) == "(\"name\" LIKE '%a%' OR \"name\" LIKE '%b%')"

        sql, params = any_like.prepare(pg)
        assert sql == '"name" LIKE ANY (ARRAY[$1, $2])'
        assert params == ("%a%", "%b%")

        negated = expr.Like(expr.Ident("name"), ["%a%", "%b%"], negated=True)
        assert negated.to_sql(pg) == "NOT (\"name\" LIKE ANY (ARRAY[E'%a%', E'%b%']))"
        assert negated.to_sql(sqlite) == "(\"name\" NOT LIKE '%a%' AND \"name\" NOT LIKE '%b%')"

        ilike_any = expr.Like(expr.Ident("name"), ["%a%", "%b%"], case_insensitive=True)
        assert ilike_any.to_sql(pg) == "\"name\" ILIKE ANY (ARRAY[E'%a%', E'%b%'])"

        like = expr.Like(expr.Ident("name"), ["%a%", "%b%"], escape="!")
        # It should render OrExpansion like when we pass `escape`
        assert like.to_sql(pg) == "(\"name\" LIKE E'%a%' ESCAPE E'!' OR \"name\" LIKE E'%b%' ESCAPE E'!')"

        assert expr.Like(expr.Ident("name"), ["%a%", "%b%"], escape="!").to_sql(sqlite) == (
            "(\"name\" LIKE '%a%' ESCAPE '!' OR \"name\" LIKE '%b%' ESCAPE '!')"
        )

        assert (
            repr(expr.Like(expr.Ident("name"), "%a%", negated=True))
            == "Like(Ident(\"name\"), Value('%a%', StringSerializer()), negated=True)"
        )


class TestCast:
    def test_new(self):
        cast = expr.Cast(expr.Ident("id"), "int")
        assert cast.get_expr() == expr.Ident("id")
        assert cast.get_data_type_name() == "int"

        cast = expr.Cast(1, "varchar(255)")
        assert cast.get_expr() == expr.Value(1)
        assert cast.get_data_type_name() == "varchar(255)"

        cast = expr.Cast(expr.Ident("x"), "some_totally_unknown_type")
        assert cast.get_data_type_name() == "some_totally_unknown_type"

        cast = expr.Cast(expr.Ident("x"), "integer")
        assert cast.get_data_type_name() == "integer"

    def test_to_sql(self):
        pg = dialects.PostgreSQL()

        assert expr.Cast(expr.Ident("id"), "int").to_sql(pg) == '"id"::int'
        assert expr.Cast(1, "varchar(255)").to_sql(pg) == "1::varchar(255)"
        assert expr.Cast(expr.Ident("id"), "INT ARRAY").to_sql(pg) == '"id"::INT ARRAY'

        assert expr.Cast(expr.Ident("id"), "int").to_sql(dialects.MySQL()) == "CAST(`id` AS int)"

        sql, params = expr.Cast(1, "INT").prepare(pg)
        assert sql == "$1::INT"
        assert params == (1,)

        assert repr(expr.Cast(expr.Ident("id"), "int")) == 'Cast(Ident("id"), "int")'


class TestTrim:
    def test_new(self):
        trim = expr.Trim(expr.Ident("s"))
        assert trim.get_expr() == expr.Ident("s")
        assert trim.get_where() == "BOTH"
        assert trim.get_characters() is None

        trim = expr.Trim(expr.Ident("s"), where="leading", characters="x")
        assert trim.get_where() == "LEADING"
        assert trim.get_characters() == expr.Value("x")

        trim = expr.Trim(expr.Ident("s"), characters=expr.Ident("b"))
        assert trim.get_characters() == expr.Ident("b")

        with pytest.raises(ValueError, match="invalid value"):
            expr.Trim(expr.Ident("s"), where="MIDDLE")
        with pytest.raises(TypeError):
            expr.Trim(expr.Ident("s"), what="x")  # pyright: ignore[reportCallIssue]

    def test_to_sql(self):
        pg = dialects.PostgreSQL()
        sqlite = dialects.SQLite()

        assert expr.Trim(expr.Ident("s")).to_sql(pg) == 'TRIM("s")'
        assert expr.Trim(expr.Ident("s"), where="LEADING").to_sql(pg) == 'TRIM(LEADING FROM "s")'
        assert expr.Trim(expr.Ident("s"), characters="x").to_sql(pg) == "TRIM(E'x' FROM \"s\")"
        assert expr.Trim(expr.Ident("s"), where="BOTH", characters="x").to_sql(pg) == "TRIM(E'x' FROM \"s\")"
        assert expr.Trim(expr.Ident("s"), where="LEADING", characters="x").to_sql(sqlite) == "LTRIM(\"s\", 'x')"

        sql, params = expr.Trim(expr.Ident("s"), characters="x").prepare(pg)
        assert sql == 'TRIM($1 FROM "s")'
        assert params == ("x",)

        assert repr(expr.Trim(expr.Ident("s"))) == 'Trim(Ident("s"))'
        assert repr(expr.Trim(expr.Ident("s"), where="LEADING", characters="x")) == (
            'Trim(Ident("s"), where="LEADING", characters=Value(\'x\', StringSerializer()))'
        )


class TestCase:
    def test_new(self):
        empty = expr.Case()
        assert empty.get_operand() is None
        assert empty.get_when() == ()
        assert empty.get_else() is None

        cond = expr.Binary(expr.Ident("id"), ">", 0)
        searched = empty.when(cond, "yes")
        assert searched is not empty
        assert empty.get_when() == ()
        when_list = searched.get_when()
        assert len(when_list) == 1
        assert isinstance(when_list[0][0], expr.Binary)
        assert when_list[0][1] == expr.Value("yes")
        assert searched.get_else() is None

        with_else = searched.else_("no")
        assert with_else is not searched
        assert searched.get_else() is None
        assert with_else.get_else() == expr.Value("no")

        simple = expr.Case(expr.Ident("status"))
        assert simple.get_operand() == expr.Ident("status")

        expr.Case().when(expr.Ident("x"), 1)
        expr.Case().when(expr.Value(1), 1)
        expr.Case().when(1, 2)

    def test_to_sql(self):
        pg = dialects.PostgreSQL()

        searched = expr.Case().when(expr.Binary(expr.Ident("id"), ">", 0), "yes").else_("no")
        assert searched.to_sql(pg) == "CASE WHEN \"id\" > 0 THEN E'yes' ELSE E'no' END"

        simple = expr.Case(expr.Ident("status")).when(expr.Binary(expr.Ident("status"), "=", "open"), 1).else_(0)
        assert simple.to_sql(pg) == 'CASE "status" WHEN "status" = E\'open\' THEN 1 ELSE 0 END'

        sql, params = searched.prepare(pg)
        assert sql == 'CASE WHEN "id" > $1 THEN $2 ELSE $3 END'
        assert params == (0, "yes", "no")


class TestCustom:
    def test_new(self):
        custom = expr.Custom("1 = 1")
        assert custom.get_sql() == "1 = 1"
        assert custom.get_args() == ()

        custom = expr.Custom("{} = {}", expr.Ident("a"), 1)
        assert custom.get_sql() == "{} = {}"
        assert custom.get_args() == (expr.Ident("a"), expr.Value(1))

    def test_to_sql(self):
        pg = dialects.PostgreSQL()

        assert expr.Custom("1 = 1").to_sql(pg) == "1 = 1"
        assert expr.Custom("{} = {}", expr.Ident("a"), 1).to_sql(pg) == '"a" = 1'
        assert expr.Custom("{{x}}").to_sql(pg) == "{x}"
        assert expr.Custom("a {{}} b").to_sql(pg) == "a {} b"
        assert expr.Custom("fn({})", expr.Ident("id")).to_sql(pg) == 'fn("id")'

        with pytest.raises(ValueError, match="placeholders"):
            expr.Custom("a {} {}", 1).to_sql(pg)

        with pytest.raises(ValueError, match="placeholders"):
            expr.Custom("a {}", 1, 2).to_sql(pg)

        sql, params = expr.Custom("x = {}", 1).prepare(pg)
        assert sql == "x = $1"
        assert params == (1,)

        with pytest.raises(ValueError, match="placeholders"):
            expr.Custom("{} {}", 1).prepare(pg)


class TestExprProtocol:
    def test_attribute(self):
        class Eq:
            __expr__ = expr.Binary(1, "=", 2)

        cust = expr.Custom("{}", Eq)
        assert isinstance(cust.get_args()[0], expr.Binary)
        assert cust.to_sql(dialects.PostgreSQL()) == "1 = 2"

    def test_property(self):
        class Eq:
            def __init__(self, a: object, b: object):
                self.a = a
                self.b = b

            @property
            def __expr__(self):
                return expr.Binary(1, "=", 2)

        cust = expr.Custom("{}", Eq(1, 2))
        assert isinstance(cust.get_args()[0], expr.Binary)
        assert cust.to_sql(dialects.PostgreSQL()) == "1 = 2"


class TestExprMethods:
    """Fluent methods build the same nodes as the constructors.

    ``==`` and ``!=`` are SQL on every node, including ``Ident`` and ``Value``.
    Python ``&`` / ``|`` are ``AND`` / ``OR``.
    """

    def test_operators(self):
        name = expr.Ident("name")
        one = expr.Value(1)
        two = expr.Value(2)
        text = expr.Value("x")

        built = [
            (name + "x", "+", name, text),
            (name - 1, "-", name, one),
            (name * 2, "*", name, two),
            (name / 2, "/", name, two),
            (name % 2, "%", name, two),
            (name < 1, "<", name, one),
            (name <= 1, "<=", name, one),
            (name > 1, ">", name, one),
            (name >= 1, ">=", name, one),
            (name == 1, "=", name, one),
            (name != 1, "<>", name, one),
            (name << 1, "<<", name, one),
            (name >> 1, ">>", name, one),
            (name & 1, "AND", name, one),
            (name | 1, "OR", name, one),
            (name.bit_and(1), "&", name, one),
            (name.bit_or(1), "|", name, one),
            (name.bit_xor(1), "^", name, one),
            (name.concat("x"), "||", name, text),
            # Reflected: the other operand is on the left.
            (1 + name, "+", one, name),
            (1 - name, "-", one, name),
            (2 * name, "*", two, name),
            (2 / name, "/", two, name),
            (2 % name, "%", two, name),
            (1 << name, "<<", one, name),
            (1 >> name, ">>", one, name),
            (1 & name, "AND", one, name),
            (1 | name, "OR", one, name),
            (one + 2, "+", one, two),
            (one == 2, "=", one, two),
            (one != 2, "<>", one, two),
            # Python swaps comparisons. There is no reflected ``<``.
            (1 < name, ">", name, one),
        ]
        for node, operator, left, right in built:
            _assert_binary(node, operator, left, right)

        assert (+name).get_operator() == "+"
        assert (+name).get_expr() == name
        assert (-name).get_operator() == "-"
        assert name.not_().get_operator() == "NOT"
        assert name.bit_not().get_operator() == "~"

        with pytest.raises(TypeError):
            ~name  # pyright: ignore[reportUnusedExpression,reportOperatorIssue]

        # ``*`` binds tighter than ``+``, so the sum is parenthesized.
        assert ((name + 1) * 2).to_sql(dialects.PostgreSQL()) == '("name" + 1) * 2'

    def test_is_accepts_none_bool_and_string(self):
        name = expr.Ident("name")
        pg = dialects.PostgreSQL()

        null = name.is_(None)
        assert isinstance(null, expr.IsEqual)
        assert null.get_expr() == name
        assert null.get_kind() == "NULL"
        assert null.get_negated() is False
        assert name.is_(True).get_kind() == "TRUE"
        assert name.is_(False).get_kind() == "FALSE"
        assert name.is_("true").get_kind() == "TRUE"

        negated = name.is_not(False)
        assert negated.get_kind() == "FALSE"
        assert negated.get_negated() is True
        assert name.is_not(None).to_sql(pg) == '"name" IS NOT NULL'
        assert name.is_(True).to_sql(pg) == '"name" IS TRUE'

        with pytest.raises(TypeError):
            name.is_(1)  # pyright: ignore[reportArgumentType]

        with pytest.raises(ValueError, match="invalid value"):
            name.is_("MAYBE")

    def test_predicates(self):
        name = expr.Ident("name")
        pg = dialects.PostgreSQL()

        between = name.between(1, 3)
        assert isinstance(between, expr.Between)
        assert between.get_low() == expr.Value(1)
        assert between.get_high() == expr.Value(3)
        assert between.get_negated() is False
        assert name.not_between(1, 3).get_negated() is True

        inside = name.is_in([1, name])
        assert isinstance(inside, expr.IsIn)
        assert inside.get_list() == expr.Tuple(1, name)
        assert name.is_not_in([1]).get_negated() is True

        distinct = name.is_distinct_from(1)
        assert isinstance(distinct, expr.IsDistinctFrom)
        assert distinct.get_right() == expr.Value(1)
        assert distinct.get_negated() is False
        assert name.is_not_distinct_from(1).get_negated() is True

        like = name.like("a%", escape="!")
        assert isinstance(like, expr.Like)
        assert like.get_pattern() == expr.Value("a%")
        assert like.get_escape() == "!"
        assert like.get_negated() is False
        assert like.get_case_insensitive() is False
        assert name.not_like("a%").get_negated() is True
        assert name.like("a%", case_insensitive=True).get_case_insensitive() is True
        assert name.not_like(["a%", "b%"], case_insensitive=True).get_pattern() == (
            expr.Value("a%"),
            expr.Value("b%"),
        )
        with pytest.raises(ValueError, match="length 1"):
            name.like("a", escape="ab")

        assert between.to_sql(pg) == '("name" BETWEEN 1 AND 3)'
        assert like.to_sql(pg) == "\"name\" LIKE E'a%' ESCAPE E'!'"

    def test_cast_and_trim(self):
        name = expr.Ident("name")
        pg = dialects.PostgreSQL()

        cast = name.cast_as("int")
        assert isinstance(cast, expr.Cast)
        assert cast.get_data_type_name() == "int"
        assert cast.to_sql(pg) == '"name"::int'

        trimmed = name.trim()
        assert isinstance(trimmed, expr.Trim)
        assert trimmed.get_where() == "BOTH"
        assert trimmed.get_characters() is None
        assert trimmed.to_sql(pg) == 'TRIM("name")'

        leading = name.trim(where="leading", characters="x")
        assert leading.get_where() == "LEADING"
        assert leading.get_characters() == expr.Value("x")
        with pytest.raises(ValueError, match="invalid value"):
            name.trim(where="NOPE")
