import pytest

from rapidquery import ddl, dialects, expr
from rapidquery.exceptions import WriteSQLError


class TestAlterTableHierarchyAndValidation:
    def test_cannot_instantiate_base(self):
        with pytest.raises(TypeError):
            ddl.AlterTable()

    def test_validation(self):
        col = ddl.Column("age", "INTEGER")
        uq = ddl.UniqueConstraint("email", name="uq_email")

        with pytest.raises(TypeError):
            ddl.AlterTableAddColumn("users", "age")  # ty: ignore[invalid-argument-type]

        with pytest.raises(TypeError):
            ddl.AlterTableAddConstraint("users", col)  # ty: ignore[invalid-argument-type]

        stmt = ddl.AlterTableAddConstraint("users", uq)
        assert isinstance(stmt, ddl.AlterTable)
        assert isinstance(stmt, ddl.DataDefinitionLanguage)
        assert isinstance(stmt.constraint, ddl.UniqueConstraint)

    def test_getters_eq_and_repr(self):
        col = ddl.Column("age", "INTEGER", default=0)
        add_col = ddl.AlterTableAddColumn(expr.Ident("public", "users"), col)
        assert isinstance(add_col, ddl.AlterTable)
        assert isinstance(add_col, ddl.DataDefinitionLanguage)
        assert add_col.table_name == expr.Ident("public", "users")
        assert add_col.column == col
        assert add_col == ddl.AlterTableAddColumn(
            expr.Ident("public", "users"), ddl.Column("age", "INTEGER", default=0)
        )
        assert add_col != ddl.AlterTableAddColumn("users", col)
        assert add_col != "users"
        assert (
            repr(add_col)
            == 'AlterTableAddColumn(Ident("public", "users"), Column("age", "INTEGER", default=Value(0, IntegerSerializer())))'
        )

        drop_col = ddl.AlterTableDropColumn("users", "age")
        assert drop_col.table_name == expr.Ident("users")
        assert drop_col.name == "age"
        assert drop_col == ddl.AlterTableDropColumn(expr.Ident("users"), "age")
        assert drop_col != add_col
        assert repr(drop_col) == 'AlterTableDropColumn(Ident("users"), "age")'

        ren_table = ddl.AlterTableRenameTable("users", "accounts")
        assert ren_table.table_name == expr.Ident("users")
        assert ren_table.name == "accounts"
        assert ren_table == ddl.AlterTableRenameTable(expr.Ident("users"), "accounts")
        assert repr(ren_table) == 'AlterTableRenameTable(Ident("users"), "accounts")'

        ren_col = ddl.AlterTableRenameColumn("users", "old_col", "new_col")
        assert ren_col.table_name == expr.Ident("users")
        assert ren_col.from_name == "old_col"
        assert ren_col.to_name == "new_col"
        assert ren_col == ddl.AlterTableRenameColumn(expr.Ident("users"), "old_col", "new_col")
        assert repr(ren_col) == 'AlterTableRenameColumn(Ident("users"), "old_col", "new_col")'

        uq = ddl.UniqueConstraint("email", name="uq_email")
        add_con = ddl.AlterTableAddConstraint("users", uq)
        assert add_con.table_name == expr.Ident("users")
        assert add_con.constraint == uq
        assert add_con == ddl.AlterTableAddConstraint(expr.Ident("users"), uq)
        assert add_con != ddl.AlterTableAddConstraint("users", ddl.PrimaryKeyConstraint("id"))
        assert repr(add_con) == 'AlterTableAddConstraint(Ident("users"), UniqueConstraint("email", name="uq_email"))'

        drop_con = ddl.AlterTableDropConstraint("users", "uq_email")
        assert drop_con.table_name == expr.Ident("users")
        assert drop_con.name == "uq_email"
        assert drop_con == ddl.AlterTableDropConstraint(expr.Ident("users"), "uq_email")
        assert repr(drop_con) == 'AlterTableDropConstraint(Ident("users"), "uq_email")'


class TestAlterTableSQL:
    def test_add_column_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.AlterTableAddColumn("users", ddl.Column("age", "INTEGER"))
        sql = stmt.to_sql(dialect)
        if isinstance(dialect, dialects.MySQL):
            assert sql == "ALTER TABLE `users` ADD COLUMN `age` INTEGER NULL"
        elif isinstance(dialect, dialects.MsSQL):
            assert sql == "ALTER TABLE [users] ADD [age] INT NULL"
        elif isinstance(dialect, dialects.Oracle):
            assert sql == 'ALTER TABLE "users" ADD "age" INTEGER NULL'
        else:
            assert sql == 'ALTER TABLE "users" ADD COLUMN "age" INTEGER NULL'

    def test_drop_column_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.AlterTableDropColumn(expr.Ident("dbo", "users"), "age")
        sql = stmt.to_sql(dialect)
        if isinstance(dialect, dialects.MySQL):
            assert sql == "ALTER TABLE `dbo`.`users` DROP COLUMN `age`"
        elif isinstance(dialect, dialects.MsSQL):
            assert sql == "ALTER TABLE [dbo].[users] DROP COLUMN [age]"
        else:
            assert sql == 'ALTER TABLE "dbo"."users" DROP COLUMN "age"'

    def test_rename_table_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.AlterTableRenameTable(expr.Ident("dbo", "users"), "accounts")
        sql = stmt.to_sql(dialect)
        if isinstance(dialect, dialects.MySQL):
            assert sql == "ALTER TABLE `dbo`.`users` RENAME TO `accounts`"
        elif isinstance(dialect, dialects.MsSQL):
            assert sql == "EXEC sp_rename N'[dbo].[users]', N'accounts'"
        else:
            assert sql == 'ALTER TABLE "dbo"."users" RENAME TO "accounts"'

    def test_rename_table_mssql_escaping_and_unquote(self):
        stmt = ddl.AlterTableRenameTable(expr.Ident(expr.Unquote("dbo"), "o'hare"), "new'table")
        assert stmt.to_sql(dialects.MsSQL()) == "EXEC sp_rename N'dbo.[o''hare]', N'new''table'"

        bad = ddl.AlterTableRenameTable(expr.Asterisk, "accounts")
        with pytest.raises(WriteSQLError, match="invalid table name"):
            _ = bad.to_sql(dialects.MsSQL())

    def test_rename_column_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.AlterTableRenameColumn(expr.Ident("dbo", "users"), "old_col", "new_col")
        sql = stmt.to_sql(dialect)
        if isinstance(dialect, dialects.MySQL):
            assert sql == "ALTER TABLE `dbo`.`users` RENAME COLUMN `old_col` TO `new_col`"
        elif isinstance(dialect, dialects.MsSQL):
            assert sql == "EXEC sp_rename N'[dbo].[users].[old_col]', N'new_col', 'COLUMN'"
        else:
            assert sql == 'ALTER TABLE "dbo"."users" RENAME COLUMN "old_col" TO "new_col"'

    def test_add_constraint(self):
        pk_named = ddl.AlterTableAddConstraint("users", ddl.PrimaryKeyConstraint("id", name="pk_users"))
        uq_unnamed = ddl.AlterTableAddConstraint("users", ddl.UniqueConstraint("email"))
        fk = ddl.AlterTableAddConstraint(
            "orders",
            ddl.ForeignKeyConstraint(
                ["user_id"],
                "users",
                ["id"],
                name="fk_orders_user",
                on_delete="CASCADE",
            ),
        )
        chk = ddl.AlterTableAddConstraint("users", ddl.CheckConstraint(expr.Ident("age") >= 18, name="chk_age"))

        # PostgreSQL, Oracle, MySQL, MsSQL support all constraint kinds
        assert (
            pk_named.to_sql(dialects.PostgreSQL()) == 'ALTER TABLE "users" ADD CONSTRAINT "pk_users" PRIMARY KEY ("id")'
        )
        assert uq_unnamed.to_sql(dialects.PostgreSQL()) == 'ALTER TABLE "users" ADD UNIQUE ("email")'
        assert (
            fk.to_sql(dialects.PostgreSQL())
            == 'ALTER TABLE "orders" ADD CONSTRAINT "fk_orders_user" FOREIGN KEY ("user_id") REFERENCES "users" ("id") ON DELETE CASCADE'
        )
        assert chk.to_sql(dialects.PostgreSQL()) == 'ALTER TABLE "users" ADD CONSTRAINT "chk_age" CHECK ("age" >= 18)'

        assert pk_named.to_sql(dialects.MySQL()) == "ALTER TABLE `users` ADD CONSTRAINT `pk_users` PRIMARY KEY (`id`)"
        assert uq_unnamed.to_sql(dialects.MySQL()) == "ALTER TABLE `users` ADD UNIQUE (`email`)"
        assert pk_named.to_sql(dialects.MsSQL()) == "ALTER TABLE [users] ADD CONSTRAINT [pk_users] PRIMARY KEY ([id])"
        assert chk.to_sql(dialects.Oracle()) == 'ALTER TABLE "users" ADD CONSTRAINT "chk_age" CHECK ("age" >= 18)'

        # DuckDB supports PrimaryKey and Unique, rejects ForeignKey and Check
        assert pk_named.to_sql(dialects.DuckDB()) == 'ALTER TABLE "users" ADD CONSTRAINT "pk_users" PRIMARY KEY ("id")'
        assert uq_unnamed.to_sql(dialects.DuckDB()) == 'ALTER TABLE "users" ADD UNIQUE ("email")'
        with pytest.raises(WriteSQLError, match="ADD FOREIGN KEY constraint in ALTER TABLE"):
            _ = fk.to_sql(dialects.DuckDB())
        with pytest.raises(WriteSQLError, match="ADD CHECK constraint in ALTER TABLE"):
            _ = chk.to_sql(dialects.DuckDB())

        # SQLite rejects all ADD CONSTRAINT variants
        for stmt in (pk_named, uq_unnamed, fk, chk):
            with pytest.raises(WriteSQLError, match="constraint in ALTER TABLE"):
                _ = stmt.to_sql(dialects.SQLite())

    def test_drop_constraint(self):
        stmt = ddl.AlterTableDropConstraint("users", "uq_email")
        assert stmt.to_sql(dialects.PostgreSQL()) == 'ALTER TABLE "users" DROP CONSTRAINT "uq_email"'
        assert stmt.to_sql(dialects.MsSQL()) == "ALTER TABLE [users] DROP CONSTRAINT [uq_email]"
        assert stmt.to_sql(dialects.Oracle()) == 'ALTER TABLE "users" DROP CONSTRAINT "uq_email"'

        for unsupported in (dialects.MySQL(), dialects.DuckDB(), dialects.SQLite()):
            with pytest.raises(WriteSQLError, match="DROP CONSTRAINT in ALTER TABLE"):
                _ = stmt.to_sql(unsupported)
