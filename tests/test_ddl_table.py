import pytest

from rapidquery import ddl, dialects, expr
from rapidquery.exceptions import WriteSQLError


class TestColumn:
    def test_new_and_getters(self):
        col = ddl.Column("id", "INTEGER", primary_key=True, unique=True, auto_increment=True)
        assert col.name == "id"
        assert col.data_type == "INTEGER"
        assert col.primary_key is True
        assert col.unique is False  # primary_key makes unique redundant
        assert col.nullable is False
        assert col.auto_increment is True
        assert col.default is None
        assert col.check is None
        assert col.comment is None
        assert col.generated is None
        assert col.generated_type is None
        assert col.extra is None
        assert col.to_expr() == expr.Ident("id")
        assert (col == "id") is False
        assert expr.Binary(col, "=", 1).to_sql(dialects.PostgreSQL()) == '"id" = 1'

        col2 = ddl.Column(
            "price",
            "INTEGER",
            nullable=True,
            default=0,
            check=expr.Ident("price") >= 0,
            comment="item price",
            extra="COLLATE utf8",
        )
        assert col2.nullable is True
        assert col2.default == expr.Value(0)
        assert col2.check == (expr.Ident("price") >= 0)
        assert col2.comment == "item price"
        assert col2.extra == "COLLATE utf8"

        gen = ddl.Column("total", "INTEGER", generated=expr.Ident("a") + expr.Ident("b"), generated_type="stored")
        assert gen.generated == (expr.Ident("a") + expr.Ident("b"))
        assert gen.generated_type == "STORED"

        with pytest.raises(ValueError, match="column name"):
            _ = ddl.Column("", "INTEGER")

        with pytest.raises(ValueError):
            _ = ddl.Column("x", "INTEGER", generated=expr.Ident("a"), generated_type="INVALID")

    def test_eq_and_repr(self):
        a = ddl.Column("id", "INTEGER", primary_key=True)
        b = ddl.Column("id", "INTEGER", primary_key=True, nullable=False)
        c = ddl.Column("id", "TEXT")
        assert a == b
        assert a != c
        assert a != "id"
        assert repr(a) == 'Column("id", "INTEGER", primary_key=True, nullable=False)'

    def test_to_sql_all_dialects(self, dialect: dialects.Dialect):
        col = ddl.Column("email", "VARCHAR(255)", unique=True, default="none")
        sql = col.to_sql(dialect)
        if isinstance(dialect, dialects.MySQL):
            assert sql == "`email` VARCHAR(255) UNIQUE NULL DEFAULT 'none'"
        elif isinstance(dialect, dialects.MsSQL):
            assert sql == "[email] VARCHAR(255) UNIQUE NULL DEFAULT N'none'"
        elif isinstance(dialect, (dialects.PostgreSQL, dialects.DuckDB)):
            assert sql == "\"email\" VARCHAR(255) UNIQUE NULL DEFAULT E'none'"
        else:
            assert sql == "\"email\" VARCHAR(255) UNIQUE NULL DEFAULT 'none'"

    def test_auto_increment(self):
        col = ddl.Column("id", "INTEGER", primary_key=True, auto_increment=True)
        assert col.to_sql(dialects.PostgreSQL()) == '"id" INTEGER PRIMARY KEY GENERATED ALWAYS AS IDENTITY NOT NULL'
        assert col.to_sql(dialects.MySQL()) == "`id` INTEGER PRIMARY KEY AUTO_INCREMENT NOT NULL"
        assert col.to_sql(dialects.SQLite()) == '"id" INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL'
        assert col.to_sql(dialects.MsSQL()) == "[id] INT PRIMARY KEY IDENTITY(1,1) NOT NULL"
        assert col.to_sql(dialects.Oracle()) == '"id" INTEGER PRIMARY KEY GENERATED ALWAYS AS IDENTITY NOT NULL'

        with pytest.raises(WriteSQLError, match="auto_increment"):
            _ = col.to_sql(dialects.DuckDB())

    def test_generated_and_comment(self):
        gen = ddl.Column(
            "full_name",
            "VARCHAR(100)",
            generated=expr.Ident("first") + expr.Ident("last"),
            generated_type="STORED",
            comment="full name",
        )
        assert (
            gen.to_sql(dialects.MySQL())
            == "`full_name` VARCHAR(100) GENERATED ALWAYS AS (`first` + `last`) STORED NULL COMMENT 'full name'"
        )
        # Comment is silently ignored on dialects without inline column comments
        assert (
            gen.to_sql(dialects.PostgreSQL())
            == '"full_name" VARCHAR(100) GENERATED ALWAYS AS ("first" + "last") STORED NULL'
        )
        assert (
            gen.to_sql(dialects.SQLite())
            == '"full_name" VARCHAR(100) GENERATED ALWAYS AS ("first" + "last") STORED NULL'
        )
        assert (
            gen.to_sql(dialects.DuckDB())
            == '"full_name" VARCHAR(100) GENERATED ALWAYS AS ("first" + "last") STORED NULL'
        )
        assert (
            gen.to_sql(dialects.Oracle())
            == '"full_name" VARCHAR(100) GENERATED ALWAYS AS ("first" + "last") STORED NULL'
        )

        with pytest.raises(WriteSQLError, match="GENERATED ALWAYS AS"):
            _ = gen.to_sql(dialects.MsSQL())


class TestConstraints:
    def test_unique_and_primary_key(self):
        uq = ddl.UniqueConstraint("email", "tenant_id", name="uq_users_email")
        assert isinstance(uq, ddl.Constraint)
        assert uq.name == "uq_users_email"
        assert uq.columns == ("email", "tenant_id")
        assert repr(uq) == 'UniqueConstraint("email", "tenant_id", name="uq_users_email")'
        assert uq.to_sql(dialects.PostgreSQL()) == 'CONSTRAINT "uq_users_email" UNIQUE ("email", "tenant_id")'
        assert uq.to_sql(dialects.MySQL()) == "CONSTRAINT `uq_users_email` UNIQUE (`email`, `tenant_id`)"

        pk = ddl.PrimaryKeyConstraint("id")
        assert isinstance(pk, ddl.Constraint)
        assert pk.name is None
        assert pk.columns == ("id",)
        assert repr(pk) == 'PrimaryKeyConstraint("id")'
        assert pk.to_sql(dialects.MsSQL()) == "PRIMARY KEY ([id])"

        assert uq == ddl.UniqueConstraint("email", "tenant_id", name="uq_users_email")
        assert uq != pk
        assert uq != "uq"

        with pytest.raises(ValueError):
            _ = ddl.UniqueConstraint()
        with pytest.raises(ValueError):
            _ = ddl.PrimaryKeyConstraint("")
        with pytest.raises(ValueError):
            _ = ddl.UniqueConstraint("a", name="")

    def test_foreign_key(self):
        fk = ddl.ForeignKeyConstraint(
            ["user_id"],
            expr.Ident("public", "users"),
            ["id"],
            name="fk_orders_user",
            on_delete="cascade",
            on_update="set null",
        )
        assert isinstance(fk, ddl.Constraint)
        assert fk.name == "fk_orders_user"
        assert fk.columns == ("user_id",)
        assert fk.references == expr.Ident("public", "users")
        assert fk.ref_columns == ("id",)
        assert fk.on_delete == "CASCADE"
        assert fk.on_update == "SET NULL"
        assert (
            fk.to_sql(dialects.PostgreSQL())
            == 'CONSTRAINT "fk_orders_user" FOREIGN KEY ("user_id") REFERENCES "public"."users" ("id") ON DELETE CASCADE ON UPDATE SET NULL'
        )

        # DuckDB does not support ON DELETE / ON UPDATE
        with pytest.raises(WriteSQLError, match="ON DELETE"):
            _ = fk.to_sql(dialects.DuckDB())

        fk_no_action = ddl.ForeignKeyConstraint(["user_id"], "users", ["id"])
        assert fk_no_action.to_sql(dialects.DuckDB()) == 'FOREIGN KEY ("user_id") REFERENCES "users" ("id")'

        with pytest.raises(ValueError):
            _ = ddl.ForeignKeyConstraint([], "users", ["id"])
        with pytest.raises(ValueError):
            _ = ddl.ForeignKeyConstraint(["user_id"], "users", [])

    def test_check(self):
        chk = ddl.CheckConstraint(expr.Ident("age") >= 18, name="chk_age")
        assert isinstance(chk, ddl.Constraint)
        assert chk.name == "chk_age"
        assert chk.expression == (expr.Ident("age") >= 18)
        assert chk.to_sql(dialects.PostgreSQL()) == 'CONSTRAINT "chk_age" CHECK ("age" >= 18)'
        assert chk.to_sql(dialects.MsSQL()) == "CONSTRAINT [chk_age] CHECK ([age] >= 18)"
        assert (
            repr(chk) == 'CheckConstraint(Binary(Ident("age"), ">=", Value(18, IntegerSerializer())), name="chk_age")'
        )


class TestCreateTable:
    def test_new_and_validation(self):
        id_col = ddl.Column("id", "INTEGER", primary_key=True)
        email_col = ddl.Column("email", "VARCHAR(255)", nullable=False)
        uq = ddl.UniqueConstraint("email", name="uq_users_email")

        stmt = ddl.CreateTable("users", id_col, email_col, uq, comment="app users", extra="WITHOUT ROWID")
        assert isinstance(stmt, ddl.DataDefinitionLanguage)
        assert stmt.name == expr.Ident("users")
        assert stmt.columns == (id_col, email_col)
        assert stmt.constraints == (uq,)
        assert isinstance(stmt.constraints[0], ddl.UniqueConstraint)
        assert stmt.if_not_exists is False
        assert stmt.temporary is False
        assert stmt.comment == "app users"
        assert stmt.extra == "WITHOUT ROWID"

        with pytest.raises(ValueError, match="at least one Column"):
            _ = ddl.CreateTable("users")

        with pytest.raises(ValueError, match="at least one Column"):
            _ = ddl.CreateTable("users", ddl.PrimaryKeyConstraint("id"))

        with pytest.raises(TypeError, match="expected Column or Constraint"):
            _ = ddl.CreateTable("users", id_col, "not_a_column")  # type: ignore[arg-type]

    def test_eq_and_repr(self):
        c1 = ddl.Column("id", "INTEGER", primary_key=True)
        c2 = ddl.Column("name", "TEXT")
        pk = ddl.PrimaryKeyConstraint("id")

        a = ddl.CreateTable("users", c1, c2, pk, if_not_exists=True)
        b = ddl.CreateTable(expr.Ident("users"), c1, c2, pk, if_not_exists=True)
        c = ddl.CreateTable("users", c1, c2, if_not_exists=False)
        assert a == b
        assert a != c
        assert a != "users"
        assert repr(a) == (
            'CreateTable(Ident("users"), Column("id", "INTEGER", primary_key=True, nullable=False), '
            'Column("name", "TEXT"), PrimaryKeyConstraint("id"), if_not_exists=True)'
        )

    def test_to_sql_all_dialects(self, dialect: dialects.Dialect):
        stmt = ddl.CreateTable(
            "users",
            ddl.Column("id", "INTEGER", primary_key=True),
            ddl.Column("email", "VARCHAR(255)", nullable=False),
            ddl.UniqueConstraint("email", name="uq_email"),
        )
        sql = stmt.to_sql(dialect)
        if isinstance(dialect, dialects.MySQL):
            assert sql == (
                "CREATE TABLE `users` (`id` INTEGER PRIMARY KEY NOT NULL, `email` VARCHAR(255) NOT NULL, "
                "CONSTRAINT `uq_email` UNIQUE (`email`))"
            )
        elif isinstance(dialect, dialects.MsSQL):
            assert sql == (
                "CREATE TABLE [users] ([id] INT PRIMARY KEY NOT NULL, [email] VARCHAR(255) NOT NULL, "
                "CONSTRAINT [uq_email] UNIQUE ([email]))"
            )
        else:
            assert sql == (
                'CREATE TABLE "users" ("id" INTEGER PRIMARY KEY NOT NULL, "email" VARCHAR(255) NOT NULL, '
                'CONSTRAINT "uq_email" UNIQUE ("email"))'
            )

    def test_if_not_exists(self):
        stmt = ddl.CreateTable(
            expr.Ident("dbo", "users"),
            ddl.Column("id", "INTEGER", primary_key=True),
            if_not_exists=True,
        )
        assert (
            stmt.to_sql(dialects.PostgreSQL())
            == 'CREATE TABLE IF NOT EXISTS "dbo"."users" ("id" INTEGER PRIMARY KEY NOT NULL)'
        )
        assert (
            stmt.to_sql(dialects.SQLite())
            == 'CREATE TABLE IF NOT EXISTS "dbo"."users" ("id" INTEGER PRIMARY KEY NOT NULL)'
        )
        assert (
            stmt.to_sql(dialects.MySQL())
            == "CREATE TABLE IF NOT EXISTS `dbo`.`users` (`id` INTEGER PRIMARY KEY NOT NULL)"
        )
        assert (
            stmt.to_sql(dialects.MsSQL())
            == "IF OBJECT_ID(N'dbo.users', 'U') IS NULL BEGIN CREATE TABLE [dbo].[users] ([id] INT PRIMARY KEY NOT NULL); END;"
        )

    def test_temporary_comment_and_extra(self):
        stmt = ddl.CreateTable(
            "tmp_users",
            ddl.Column("id", "INTEGER", primary_key=True),
            temporary=True,
            comment="temp users",
            extra="ENGINE=InnoDB",
        )
        assert (
            stmt.to_sql(dialects.MySQL())
            == "CREATE TEMPORARY TABLE `tmp_users` (`id` INTEGER PRIMARY KEY NOT NULL) COMMENT 'temp users' ENGINE=InnoDB"
        )
        # Table comment is silently ignored when unsupported
        assert (
            stmt.to_sql(dialects.PostgreSQL())
            == 'CREATE TEMPORARY TABLE "tmp_users" ("id" INTEGER PRIMARY KEY NOT NULL) ENGINE=InnoDB'
        )
        assert (
            stmt.to_sql(dialects.Oracle())
            == 'CREATE PRIVATE TEMPORARY TABLE "tmp_users" ("id" INTEGER PRIMARY KEY NOT NULL) ENGINE=InnoDB'
        )

        with pytest.raises(WriteSQLError, match="temporary tables"):
            _ = stmt.to_sql(dialects.MsSQL())

class TestDropTable:
    def test_new_and_validation(self):
        stmt = ddl.DropTable("users")

        assert stmt.name == expr.Ident("users")
        assert stmt.if_exists is False
        assert stmt.behavior is None
        assert repr(stmt) == 'DropTable(Ident("users"))'

        full = ddl.DropTable(
            "users",
            if_exists=True,
            behavior="cascade",
        )

        assert full.if_exists is True
        assert full.behavior == "CASCADE"
        assert repr(full) == (
            'DropTable(Ident("users"), if_exists=True, behavior="CASCADE")'
        )

        restrict = ddl.DropTable("users", behavior="Restrict")
        assert restrict.behavior == "RESTRICT"

        with pytest.raises(ValueError):
            _ = ddl.DropTable("users", behavior="invalid")

    def test_if_exists(self):
        stmt = ddl.DropTable("users", if_exists=True)

        for d in (
            dialects.DuckDB(),
            dialects.MsSQL(),
            dialects.MySQL(),
            dialects.Oracle(),
            dialects.PostgreSQL(),
            dialects.SQLite(),
        ):
            assert "IF EXISTS" in stmt.to_sql(d)

    def test_behavior(self):
        cascade = ddl.DropTable("users", behavior="CASCADE")
        restrict = ddl.DropTable("users", behavior="RESTRICT")

        assert cascade.to_sql(dialects.PostgreSQL()) == (
            'DROP TABLE "users" CASCADE'
        )
        assert restrict.to_sql(dialects.PostgreSQL()) == (
            'DROP TABLE "users" RESTRICT'
        )

        assert cascade.to_sql(dialects.Oracle()) == (
            'DROP TABLE "users" CASCADE CONSTRAINTS'
        )

        assert cascade.to_sql(dialects.DuckDB()) == (
            'DROP TABLE "users" CASCADE'
        )
        assert restrict.to_sql(dialects.DuckDB()) == (
            'DROP TABLE "users" RESTRICT'
        )

        assert cascade.to_sql(dialects.MySQL()) == (
            'DROP TABLE `users` CASCADE'
        )
        assert restrict.to_sql(dialects.MySQL()) == (
            'DROP TABLE `users` RESTRICT'
        )

        with pytest.raises(WriteSQLError, match="CASCADE in DROP TABLE"):
            _ = cascade.to_sql(dialects.SQLite())

        with pytest.raises(WriteSQLError, match="RESTRICT in DROP TABLE"):
            _ = restrict.to_sql(dialects.Oracle())

        with pytest.raises(WriteSQLError, match="CASCADE in DROP TABLE"):
            _ = cascade.to_sql(dialects.MsSQL())

        with pytest.raises(WriteSQLError, match="RESTRICT in DROP TABLE"):
            _ = restrict.to_sql(dialects.MsSQL())
