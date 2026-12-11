import pytest

from rapidquery import ddl, dialects, expr
from rapidquery.exceptions import WriteSQLError


class TestIndexColumn:
    def test_new_and_getters(self):
        col = ddl.IndexColumn("id")
        assert col.column == expr.Ident("id")
        assert col.order == "ASC"
        assert repr(col) == 'IndexColumn(Ident("id"))'

        col_desc = ddl.IndexColumn(expr.Function("LOWER", "email"), order="desc")
        assert col_desc.column == expr.Function("LOWER", "email")
        assert col_desc.order == "DESC"
        assert (
            repr(col_desc)
            == 'IndexColumn(Function(Ident("LOWER"), Value(\'email\', StringSerializer())), order="DESC")'
        )

        with pytest.raises(ValueError):
            _ = ddl.IndexColumn("id", order="INVALID")

    def test_eq(self):
        assert ddl.IndexColumn("id") == ddl.IndexColumn("id", order="ASC")
        assert ddl.IndexColumn("id") != ddl.IndexColumn("id", order="DESC")
        assert ddl.IndexColumn("id") != "id"


class TestCreateIndex:
    def test_new_and_validation(self):
        stmt = ddl.CreateIndex("idx_users_email", "users", ["email"])
        assert stmt.name == "idx_users_email"
        assert stmt.table_name == expr.Ident("users")
        assert stmt.columns == (ddl.IndexColumn("email"),)
        assert stmt.unique is False
        assert stmt.if_not_exists is False
        assert stmt.include == []
        assert stmt.predicate is None
        assert stmt.index_type is None
        assert repr(stmt) == 'CreateIndex("idx_users_email", Ident("users"), [IndexColumn(Ident("email"))])'

        full = ddl.CreateIndex(
            "idx_users_active",
            expr.Ident("public", "users"),
            [ddl.IndexColumn("email", order="DESC"), expr.Function("LOWER", expr.Ident("name"))],
            unique=True,
            if_not_exists=True,
            include=["id"],
            predicate=expr.Ident("active") == True,  # noqa: E712
            index_type="BTREE",
        )
        assert full.unique is True
        assert full.if_not_exists is True
        assert full.include == ["id"]
        assert full.predicate == (expr.Ident("active") == True)  # noqa: E712
        assert full.index_type == "BTREE"

        with pytest.raises(ValueError, match="index name"):
            _ = ddl.CreateIndex("", "users", ["email"])

        with pytest.raises(ValueError, match="columns"):
            _ = ddl.CreateIndex("idx", "users", [])

        with pytest.raises(ValueError, match="INCLUDE"):
            _ = ddl.CreateIndex("idx", "users", ["email"], include=[""])

        with pytest.raises(ValueError, match="index_type"):
            _ = ddl.CreateIndex("idx", "users", ["email"], index_type="")

    def test_eq(self):
        a = ddl.CreateIndex("idx", "users", ["email"])
        b = ddl.CreateIndex("idx", "users", [ddl.IndexColumn("email", order="ASC")])
        c = ddl.CreateIndex("idx", "users", ["email"], unique=True)
        assert a == b
        assert a != c
        assert a != "idx"

    def test_basic_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.CreateIndex("idx_users_email", "users", ["email"])
        sql = stmt.to_sql(dialect)
        if isinstance(dialect, dialects.MySQL):
            assert sql == "CREATE INDEX `idx_users_email` ON `users` (`email` ASC)"
        elif isinstance(dialect, dialects.MsSQL):
            assert sql == "CREATE INDEX [idx_users_email] ON [users] ([email] ASC)"
        else:
            assert sql == 'CREATE INDEX "idx_users_email" ON "users" ("email" ASC)'

    def test_unique_and_if_not_exists(self):
        stmt = ddl.CreateIndex("idx_u", "users", [ddl.IndexColumn("id", order="DESC")], unique=True, if_not_exists=True)
        assert stmt.to_sql(dialects.PostgreSQL()) == 'CREATE UNIQUE INDEX IF NOT EXISTS "idx_u" ON "users" ("id" DESC)'
        assert stmt.to_sql(dialects.DuckDB()) == 'CREATE UNIQUE INDEX IF NOT EXISTS "idx_u" ON "users" ("id" DESC)'
        assert stmt.to_sql(dialects.SQLite()) == 'CREATE UNIQUE INDEX IF NOT EXISTS "idx_u" ON "users" ("id" DESC)'

        for unsupported in (dialects.MySQL(), dialects.MsSQL(), dialects.Oracle()):
            with pytest.raises(WriteSQLError, match="IF NOT EXISTS in CREATE INDEX"):
                _ = stmt.to_sql(unsupported)

    def test_index_type_placement(self):
        stmt = ddl.CreateIndex("idx_gin", "docs", ["body"], index_type="GIN")
        assert stmt.to_sql(dialects.PostgreSQL()) == 'CREATE INDEX "idx_gin" ON "docs" USING GIN ("body" ASC)'

        btree = ddl.CreateIndex("idx_bt", "docs", ["body"], index_type="BTREE")
        assert btree.to_sql(dialects.DuckDB()) == 'CREATE INDEX "idx_bt" ON "docs" ("body" ASC) USING BTREE'
        assert btree.to_sql(dialects.MySQL()) == "CREATE INDEX `idx_bt` ON `docs` (`body` ASC) USING BTREE"

        for unsupported in (dialects.SQLite(), dialects.MsSQL(), dialects.Oracle()):
            with pytest.raises(WriteSQLError, match="USING in CREATE INDEX"):
                _ = btree.to_sql(unsupported)

    def test_expression_columns(self):
        stmt = ddl.CreateIndex("idx_lower", "users", [expr.Function(expr.Unquote("LOWER"), expr.Ident("email"))])
        assert stmt.to_sql(dialects.PostgreSQL()) == 'CREATE INDEX "idx_lower" ON "users" ((LOWER("email")) ASC)'
        assert stmt.to_sql(dialects.SQLite()) == 'CREATE INDEX "idx_lower" ON "users" ((LOWER("email")) ASC)'
        assert stmt.to_sql(dialects.MySQL()) == "CREATE INDEX `idx_lower` ON `users` ((LOWER(`email`)) ASC)"

        with pytest.raises(WriteSQLError, match="expression columns in CREATE INDEX"):
            _ = stmt.to_sql(dialects.MsSQL())

    def test_include_and_predicate(self):
        stmt = ddl.CreateIndex(
            "idx_inc",
            "users",
            ["email"],
            include=["name", "role"],
            predicate=expr.Ident("deleted_at").is_(None),
        )
        assert (
            stmt.to_sql(dialects.PostgreSQL())
            == 'CREATE INDEX "idx_inc" ON "users" ("email" ASC) INCLUDE ("name", "role") WHERE "deleted_at" IS NULL'
        )
        assert (
            stmt.to_sql(dialects.MsSQL())
            == "CREATE INDEX [idx_inc] ON [users] ([email] ASC) INCLUDE ([name], [role]) WHERE [deleted_at] IS NULL"
        )

        # SQLite supports WHERE but not INCLUDE
        with pytest.raises(WriteSQLError, match="INCLUDE in CREATE INDEX"):
            _ = stmt.to_sql(dialects.SQLite())

        partial_only = ddl.CreateIndex("idx_p", "users", ["email"], predicate=expr.Ident("active") == True)  # noqa: E712
        assert (
            partial_only.to_sql(dialects.SQLite()) == 'CREATE INDEX "idx_p" ON "users" ("email" ASC) WHERE "active" = 1'
        )

        for unsupported in (dialects.MySQL(), dialects.DuckDB(), dialects.Oracle()):
            with pytest.raises(WriteSQLError, match="WHERE in CREATE INDEX"):
                _ = partial_only.to_sql(unsupported)


class TestDropIndex:
    def test_new_and_validation(self):
        stmt = ddl.DropIndex("idx_users_email")
        assert stmt.name == "idx_users_email"
        assert stmt.table_name is None
        assert stmt.if_exists is False
        assert stmt.behavior is None
        assert repr(stmt) == 'DropIndex("idx_users_email")'

        full = ddl.DropIndex("idx", table_name="users", if_exists=True, behavior="cascade")
        assert full.table_name == expr.Ident("users")
        assert full.if_exists is True
        assert full.behavior == "CASCADE"
        assert repr(full) == 'DropIndex("idx", table_name=Ident("users"), if_exists=True, behavior="CASCADE")'

        with pytest.raises(ValueError, match="index name"):
            _ = ddl.DropIndex("")

        with pytest.raises(ValueError):
            _ = ddl.DropIndex("idx", behavior="invalid")

        assert ddl.DropIndex("idx") == ddl.DropIndex("idx")
        assert hash(ddl.DropIndex("idx")) == hash(ddl.DropIndex("idx"))

    def test_name_only_dialects(self):
        stmt = ddl.DropIndex("idx_users_email", if_exists=True)
        assert stmt.to_sql(dialects.PostgreSQL()) == 'DROP INDEX IF EXISTS "idx_users_email"'
        assert stmt.to_sql(dialects.DuckDB()) == 'DROP INDEX IF EXISTS "idx_users_email"'
        assert stmt.to_sql(dialects.SQLite()) == 'DROP INDEX IF EXISTS "idx_users_email"'

        # Oracle supports `IF EXISTS` in new versions
        assert ddl.DropIndex("idx_users_email").to_sql(dialects.Oracle()) == 'DROP INDEX "idx_users_email"'

        # with pytest.raises(WriteSQLError, match="IF EXISTS in DROP INDEX"):
        _ = stmt.to_sql(dialects.Oracle())

        # NameOnly dialects ignore table_name
        with_table = ddl.DropIndex("idx_users_email", table_name="users")
        for d in (dialects.PostgreSQL(), dialects.DuckDB(), dialects.SQLite(), dialects.Oracle()):
            with_table.to_sql(d)

    def test_on_table_dialects(self):
        stmt = ddl.DropIndex("idx_users_email", table_name="users")
        assert stmt.to_sql(dialects.MySQL()) == "DROP INDEX `idx_users_email` ON `users`"
        assert stmt.to_sql(dialects.MsSQL()) == "DROP INDEX [idx_users_email] ON [users]"

        # Missing table_name
        no_table = ddl.DropIndex("idx_users_email")
        for d in (dialects.MySQL(), dialects.MsSQL()):
            with pytest.raises(WriteSQLError, match="requires table_name"):
                _ = no_table.to_sql(d)

        # MsSQL supports IF EXISTS; MySQL does not
        if_ex = ddl.DropIndex("idx_users_email", table_name="users", if_exists=True)
        assert if_ex.to_sql(dialects.MsSQL()) == "DROP INDEX IF EXISTS [idx_users_email] ON [users]"
        with pytest.raises(WriteSQLError, match="IF EXISTS in DROP INDEX"):
            _ = if_ex.to_sql(dialects.MySQL())

    def test_behavior(self):
        cascade = ddl.DropIndex("idx", behavior="CASCADE")
        restrict = ddl.DropIndex("idx", behavior="RESTRICT")

        assert cascade.to_sql(dialects.PostgreSQL()) == 'DROP INDEX "idx" CASCADE'
        assert restrict.to_sql(dialects.PostgreSQL()) == 'DROP INDEX "idx" RESTRICT'
        assert cascade.to_sql(dialects.DuckDB()) == 'DROP INDEX "idx" CASCADE'

        with pytest.raises(WriteSQLError, match="RESTRICT in DROP INDEX"):
            _ = restrict.to_sql(dialects.DuckDB())

        with pytest.raises(WriteSQLError, match="CASCADE in DROP INDEX"):
            _ = cascade.to_sql(dialects.SQLite())
