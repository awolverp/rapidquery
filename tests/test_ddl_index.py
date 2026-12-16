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
        stmt = ddl.DropIndex("idx_users_email", "users")
        assert stmt.name == "idx_users_email"
        assert stmt.table_name == expr.Ident("users")
        assert stmt.if_exists is False
        assert stmt.behavior is None
        assert repr(stmt) == 'DropIndex("idx_users_email", Ident("users"))'

        full = ddl.DropIndex("idx", expr.Ident("public", "users"), if_exists=True, behavior="cascade")
        assert full.table_name == expr.Ident("public", "users")
        assert full.if_exists is True
        assert full.behavior == "CASCADE"
        assert repr(full) == 'DropIndex("idx", Ident("public", "users"), if_exists=True, behavior="CASCADE")'

        with pytest.raises(TypeError):
            _ = ddl.DropIndex("idx_users_email")  # ty: ignore[missing-argument]

        with pytest.raises(ValueError, match="index name"):
            _ = ddl.DropIndex("", "users")

        with pytest.raises(ValueError):
            _ = ddl.DropIndex("idx", "users", behavior="invalid")

        assert ddl.DropIndex("idx", "users") == ddl.DropIndex("idx", expr.Ident("users"))
        assert ddl.DropIndex("idx", "users") != ddl.DropIndex("idx", "accounts")
        assert hash(ddl.DropIndex("idx", "users")) == hash(ddl.DropIndex("idx", expr.Ident("users")))

    def test_name_only_dialects(self):
        stmt = ddl.DropIndex("idx_users_email", "users", if_exists=True)
        assert stmt.to_sql(dialects.PostgreSQL()) == 'DROP INDEX IF EXISTS "idx_users_email"'
        assert stmt.to_sql(dialects.DuckDB()) == 'DROP INDEX IF EXISTS "idx_users_email"'
        assert stmt.to_sql(dialects.SQLite()) == 'DROP INDEX IF EXISTS "idx_users_email"'
        assert stmt.to_sql(dialects.Oracle()) == 'DROP INDEX IF EXISTS "idx_users_email"'

        no_if_exists = ddl.DropIndex("idx_users_email", expr.Ident("public", "users"))
        for d in (dialects.PostgreSQL(), dialects.DuckDB(), dialects.SQLite(), dialects.Oracle()):
            assert no_if_exists.to_sql(d) == 'DROP INDEX "idx_users_email"'

    def test_on_table_dialects(self):
        stmt = ddl.DropIndex("idx_users_email", "users")
        assert stmt.to_sql(dialects.MySQL()) == "DROP INDEX `idx_users_email` ON `users`"
        assert stmt.to_sql(dialects.MsSQL()) == "DROP INDEX [idx_users_email] ON [users]"

        # MsSQL supports IF EXISTS; MySQL does not
        if_ex = ddl.DropIndex("idx_users_email", "users", if_exists=True)
        assert if_ex.to_sql(dialects.MsSQL()) == "DROP INDEX IF EXISTS [idx_users_email] ON [users]"
        with pytest.raises(WriteSQLError, match="IF EXISTS in DROP INDEX"):
            _ = if_ex.to_sql(dialects.MySQL())

    def test_behavior(self):
        cascade = ddl.DropIndex("idx", "users", behavior="CASCADE")
        restrict = ddl.DropIndex("idx", "users", behavior="RESTRICT")

        assert cascade.to_sql(dialects.PostgreSQL()) == 'DROP INDEX "idx" CASCADE'
        assert restrict.to_sql(dialects.PostgreSQL()) == 'DROP INDEX "idx" RESTRICT'
        assert cascade.to_sql(dialects.DuckDB()) == 'DROP INDEX "idx" CASCADE'

        with pytest.raises(WriteSQLError, match="RESTRICT in DROP INDEX"):
            _ = restrict.to_sql(dialects.DuckDB())

        with pytest.raises(WriteSQLError, match="CASCADE in DROP INDEX"):
            _ = cascade.to_sql(dialects.SQLite())


class TestAlterIndexHierarchyAndValidation:
    def test_cannot_instantiate_base(self):
        with pytest.raises(TypeError):
            ddl.AlterIndex()

    def test_validation(self):
        with pytest.raises(ValueError, match="index name"):
            _ = ddl.AlterIndexRename("", "users", "idx_v2")

        with pytest.raises(ValueError, match="new index name"):
            _ = ddl.AlterIndexRename("idx", "users", "")

        with pytest.raises(ValueError, match="index name"):
            _ = ddl.AlterIndexRebuild("", "users")

        with pytest.raises(TypeError):
            _ = ddl.AlterIndexRename("idx", ["public", "users"], "idx_v2")  # ty: ignore[invalid-argument-type]

        with pytest.raises(TypeError):
            _ = ddl.AlterIndexRebuild("idx", 123)  # ty: ignore[invalid-argument-type]

    def test_getters_eq_hash_and_repr(self):
        ren = ddl.AlterIndexRename("idx_users_email", expr.Ident("dbo", "users"), "idx_users_email_v2")
        assert isinstance(ren, ddl.AlterIndex)
        assert isinstance(ren, ddl.DataDefinitionLanguage)
        assert ren.name == "idx_users_email"
        assert ren.table_name == expr.Ident("dbo", "users")
        assert ren.to_name == "idx_users_email_v2"
        assert ren == ddl.AlterIndexRename("idx_users_email", expr.Ident("dbo", "users"), "idx_users_email_v2")
        assert ren != ddl.AlterIndexRename("idx_users_email", "users", "idx_users_email_v2")
        assert hash(ren) == hash(
            ddl.AlterIndexRename("idx_users_email", expr.Ident("dbo", "users"), "idx_users_email_v2")
        )
        assert repr(ren) == 'AlterIndexRename("idx_users_email", Ident("dbo", "users"), "idx_users_email_v2")'

        reb = ddl.AlterIndexRebuild("idx_users_email", "users")
        assert isinstance(reb, ddl.AlterIndex)
        assert isinstance(reb, ddl.DataDefinitionLanguage)
        assert reb.name == "idx_users_email"
        assert reb.table_name == expr.Ident("users")
        assert reb.online is False
        assert reb == ddl.AlterIndexRebuild("idx_users_email", expr.Ident("users"), online=False)
        assert reb != ddl.AlterIndexRebuild("idx_users_email", "users", online=True)
        assert reb != ren
        assert reb != "idx_users_email"
        assert hash(reb) == hash(ddl.AlterIndexRebuild("idx_users_email", expr.Ident("users")))
        assert repr(reb) == 'AlterIndexRebuild("idx_users_email", Ident("users"))'

        reb_online = ddl.AlterIndexRebuild("idx_users_email", expr.Ident("dbo", "users"), online=True)
        assert reb_online.online is True
        assert repr(reb_online) == 'AlterIndexRebuild("idx_users_email", Ident("dbo", "users"), online=True)'


class TestAlterIndexSQL:
    def test_rename_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.AlterIndexRename("idx_users_email", "users", "idx_users_email_v2")
        if isinstance(dialect, (dialects.PostgreSQL, dialects.Oracle)):
            assert stmt.to_sql(dialect) == 'ALTER INDEX "idx_users_email" RENAME TO "idx_users_email_v2"'
        elif isinstance(dialect, dialects.MySQL):
            assert stmt.to_sql(dialect) == "ALTER TABLE `users` RENAME INDEX `idx_users_email` TO `idx_users_email_v2`"
        elif isinstance(dialect, dialects.MsSQL):
            assert stmt.to_sql(dialect) == "EXEC sp_rename N'[users].[idx_users_email]', N'idx_users_email_v2', 'INDEX'"
        else:
            with pytest.raises(WriteSQLError, match="ALTER INDEX ... RENAME"):
                _ = stmt.to_sql(dialect)

    def test_rename_qualified_and_mssql_escaping(self):
        qualified = ddl.AlterIndexRename("idx_users_email", expr.Ident("dbo", "users"), "idx_users_email_v2")
        assert qualified.to_sql(dialects.PostgreSQL()) == 'ALTER INDEX "idx_users_email" RENAME TO "idx_users_email_v2"'
        assert qualified.to_sql(dialects.Oracle()) == 'ALTER INDEX "idx_users_email" RENAME TO "idx_users_email_v2"'
        assert (
            qualified.to_sql(dialects.MySQL())
            == "ALTER TABLE `dbo`.`users` RENAME INDEX `idx_users_email` TO `idx_users_email_v2`"
        )
        assert (
            qualified.to_sql(dialects.MsSQL())
            == "EXEC sp_rename N'[dbo].[users].[idx_users_email]', N'idx_users_email_v2', 'INDEX'"
        )

        unquoted = ddl.AlterIndexRename("idx", expr.Ident(expr.Unquote("dbo"), "o'hare"), "new'idx")
        assert unquoted.to_sql(dialects.MsSQL()) == "EXEC sp_rename N'dbo.[o''hare].[idx]', N'new''idx', 'INDEX'"

        bad = ddl.AlterIndexRename("idx", expr.Asterisk, "idx_v2")
        with pytest.raises(WriteSQLError, match="invalid table name"):
            _ = bad.to_sql(dialects.MsSQL())

    def test_rebuild_all_dialects(self, dialect: dialects.Dialect):
        offline = ddl.AlterIndexRebuild("idx_users_email", expr.Ident("dbo", "users"))
        online = ddl.AlterIndexRebuild("idx_users_email", expr.Ident("dbo", "users"), online=True)

        if isinstance(dialect, dialects.PostgreSQL):
            assert offline.to_sql(dialect) == 'REINDEX INDEX "idx_users_email"'
            assert online.to_sql(dialect) == 'REINDEX INDEX CONCURRENTLY "idx_users_email"'
        elif isinstance(dialect, dialects.Oracle):
            assert offline.to_sql(dialect) == 'ALTER INDEX "idx_users_email" REBUILD'
            assert online.to_sql(dialect) == 'ALTER INDEX "idx_users_email" REBUILD ONLINE'
        elif isinstance(dialect, dialects.MsSQL):
            assert offline.to_sql(dialect) == "ALTER INDEX [idx_users_email] ON [dbo].[users] REBUILD"
            assert online.to_sql(dialect) == "ALTER INDEX [idx_users_email] ON [dbo].[users] REBUILD WITH (ONLINE = ON)"
        else:
            with pytest.raises(WriteSQLError, match="ALTER INDEX ... REBUILD"):
                _ = offline.to_sql(dialect)
            with pytest.raises(WriteSQLError, match="ALTER INDEX ... REBUILD"):
                _ = online.to_sql(dialect)
