use crate::ast::ddl;
use crate::ast::expr;
use crate::dialects;
use crate::dialects::DialectExt;
use crate::error;

impl super::WriteSQL for ddl::CreateSchema {
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), error::Error> {
        let features = dialect.config().create_schema_features;

        if !features.contains(dialects::abc::CreateSchemaFeaturesFlag::SUPPORTED) {
            return Err(error::Error::write_sql_error(
                "CREATE SCHEMA is not supported by this dialect",
            ));
        }

        out.write_str("CREATE SCHEMA ");

        if self.if_not_exists {
            if !features.contains(dialects::abc::CreateSchemaFeaturesFlag::IF_NOT_EXISTS) {
                return Err(error::Error::write_sql_error(
                    "IF NOT EXISTS in CREATE SCHEMA is not supported by this dialect",
                ));
            }

            out.write_str("IF NOT EXISTS ");
        }

        dialect.write_identifier(out, &self.name);

        if let Some(auth) = &self.authorization {
            if !features.contains(dialects::abc::CreateSchemaFeaturesFlag::AUTHORIZATION) {
                return Err(error::Error::write_sql_error(
                    "AUTHORIZATION in CREATE SCHEMA is not supported by this dialect",
                ));
            }

            out.write_str(" AUTHORIZATION ");
            dialect.write_identifier(out, auth);
        }

        Ok(())
    }
}

impl super::WriteSQL for ddl::DropSchema {
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), error::Error> {
        let features = dialect.config().drop_schema_features;

        if !features.contains(dialects::abc::DropSchemaFeaturesFlag::SUPPORTED) {
            return Err(error::Error::write_sql_error(
                "DROP SCHEMA is not supported by this dialect",
            ));
        }

        out.write_str("DROP SCHEMA ");

        if self.if_exists {
            if !features.contains(dialects::abc::DropSchemaFeaturesFlag::IF_EXISTS) {
                return Err(error::Error::write_sql_error(
                    "IF EXISTS in DROP SCHEMA is not supported by this dialect",
                ));
            }

            out.write_str("IF EXISTS ");
        }

        dialect.write_identifier(out, &self.name);

        if let Some(x) = self.behavior {
            if !features.contains(dialects::abc::DropSchemaFeaturesFlag::BEHAVIOR) {
                return Err(error::Error::write_sql_error(
                    "CASCADE/RESTRICT in DROP SCHEMA is not supported by this dialect",
                ));
            }

            out.write(' ');
            out.write_str(x.into());
        }

        Ok(())
    }
}

impl super::WriteSQL for ddl::DropTable {
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), error::Error> {
        let features = &dialect.config().drop_table_features;

        if self.if_exists && !features.if_exists {
            return Err(error::Error::write_sql_error(
                "IF EXISTS in DROP TABLE is not supported by this dialect",
            ));
        }

        match self.behavior {
            Some(ddl::DropBehavior::Cascade) if features.cascade.is_none() => {
                return Err(error::Error::write_sql_error(
                    "CASCADE in DROP TABLE is not supported by this dialect",
                ));
            }
            Some(ddl::DropBehavior::Restrict) if !features.restrict => {
                return Err(error::Error::write_sql_error(
                    "RESTRICT in DROP TABLE is not supported by this dialect",
                ));
            }
            _ => {}
        }

        out.write_str("DROP TABLE ");

        if self.if_exists {
            out.write_str("IF EXISTS ");
        }

        self.name.write_sql(dialect, out)?;

        if let Some(behavior) = self.behavior {
            out.write(' ');

            match behavior {
                ddl::DropBehavior::Cascade => {
                    out.write_str(features.cascade.unwrap());
                }
                ddl::DropBehavior::Restrict => {
                    out.write_str("RESTRICT");
                }
            }
        }

        Ok(())
    }
}

impl super::WriteSQL for ddl::IndexColumn {
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), error::Error> {
        let features = &dialect.config().create_index_features;

        if !features.column_order && matches!(self.order, ddl::Order::Desc) {
            return Err(error::Error::write_sql_error(
                "DESC in CREATE INDEX is not supported by this dialect",
            ));
        }

        match self.column.as_ref() {
            expr::ExprData::Ident(ident) => ident.write_sql(dialect, out)?,
            _ => {
                if !features.expressions {
                    return Err(error::Error::write_sql_error(
                        "expression columns in CREATE INDEX are not supported by this dialect",
                    ));
                }

                out.write('(');
                self.column.write_sql(dialect, out)?;
                out.write(')');
            }
        }

        if features.column_order {
            out.write(' ');
            out.write_str(self.order.into());
        }

        Ok(())
    }
}

impl super::WriteSQL for ddl::CreateIndex {
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), error::Error> {
        let features = &dialect.config().create_index_features;

        if self.if_not_exists && !features.if_not_exists {
            return Err(error::Error::write_sql_error(
                "IF NOT EXISTS in CREATE INDEX is not supported by this dialect",
            ));
        }

        let using = match (&self.index_type, &features.index_type) {
            (None, _) => None,
            (Some(_), dialects::abc::IndexTypePlacement::Unsupported) => {
                return Err(error::Error::write_sql_error(
                    "USING in CREATE INDEX is not supported by this dialect",
                ));
            }
            (Some(text), dialects::abc::IndexTypePlacement::BeforeColumns) => {
                Some((true, text.as_str()))
            }
            (Some(text), dialects::abc::IndexTypePlacement::AfterColumns) => {
                Some((false, text.as_str()))
            }
        };

        if self.unique {
            out.write_str("CREATE UNIQUE INDEX ");
        } else {
            out.write_str("CREATE INDEX ");
        }

        if self.if_not_exists {
            out.write_str("IF NOT EXISTS ");
        }

        dialect.write_identifier(out, &self.name);
        out.write_str(" ON ");
        self.table_name.write_sql(dialect, out)?;

        if let Some((true, text)) = using {
            out.write_str(" USING ");
            out.write_str(text);
        }

        out.write_str(" (");
        for (index, column) in self.columns.iter().enumerate() {
            if index > 0 {
                out.write_str(", ");
            }
            column.write_sql(dialect, out)?;
        }
        out.write(')');

        if let Some((false, text)) = using {
            out.write_str(" USING ");
            out.write_str(text);
        }

        if !self.include.is_empty() {
            if !features.include {
                return Err(error::Error::write_sql_error(
                    "INCLUDE in CREATE INDEX is not supported by this dialect",
                ));
            }

            out.write_str(" INCLUDE (");
            for (index, name) in self.include.iter().enumerate() {
                if index > 0 {
                    out.write_str(", ");
                }
                dialect.write_identifier(out, name.as_str());
            }
            out.write(')');
        }

        if let Some(predicate) = &self.predicate {
            if !features.partial {
                return Err(error::Error::write_sql_error(
                    "WHERE in CREATE INDEX is not supported by this dialect",
                ));
            }

            out.write_str(" WHERE ");
            predicate.write_sql(dialect, out)?;
        }

        Ok(())
    }
}

impl super::WriteSQL for ddl::DropIndex {
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), error::Error> {
        let features = &dialect.config().drop_index_features;

        if self.if_exists && !features.if_exists {
            return Err(error::Error::write_sql_error(
                "IF EXISTS in DROP INDEX is not supported by this dialect",
            ));
        }

        match self.behavior {
            Some(ddl::DropBehavior::Cascade) if !features.cascade => {
                return Err(error::Error::write_sql_error(
                    "CASCADE in DROP INDEX is not supported by this dialect",
                ));
            }
            Some(ddl::DropBehavior::Restrict) if !features.restrict => {
                return Err(error::Error::write_sql_error(
                    "RESTRICT in DROP INDEX is not supported by this dialect",
                ));
            }
            _ => {}
        }

        out.write_str("DROP INDEX ");
        if self.if_exists {
            out.write_str("IF EXISTS ");
        }

        match &features.table {
            dialects::abc::DropIndexTable::NameOnly => {
                dialect.write_identifier(out, &self.name);
            }
            dialects::abc::DropIndexTable::On => {
                dialect.write_identifier(out, &self.name);
                out.write_str(" ON ");
                self.table_name.write_sql(dialect, out)?;
            }
            dialects::abc::DropIndexTable::Qualified => {
                self.table_name.write_sql(dialect, out)?;
                out.write('.');
                dialect.write_identifier(out, &self.name);
            }
        }

        if let Some(behavior) = self.behavior {
            out.write(' ');
            out.write_str(behavior.into());
        }

        Ok(())
    }
}

impl super::WriteSQL for ddl::Column {
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), error::Error> {
        let config = dialect.config();

        dialect.write_identifier(out, &self.name);
        out.write(' ');
        self.data_type.write_sql(dialect, out)?;

        if let Some(generated) = &self.generated {
            if !config
                .column_features
                .features
                .contains(dialects::abc::ColumnFeatureFlags::GENERATED)
            {
                return Err(error::Error::write_sql_error(
                    "GENERATED ALWAYS AS is not supported by this dialect",
                ));
            }

            out.write_str(" GENERATED ALWAYS AS (");
            generated.expression.write_sql(dialect, out)?;
            out.write(')');

            if let Some(typ) = generated.generated_type {
                out.write(' ');
                out.write_str(typ.into());
            }
        }

        if self.primary_key {
            out.write_str(" PRIMARY KEY");
        }
        if self.unique {
            out.write_str(" UNIQUE");
        }

        if self.auto_increment {
            let Some(kw) = config.column_features.auto_increment else {
                return Err(error::Error::write_sql_error(
                    "auto_increment is not supported by this dialect",
                ));
            };

            out.write(' ');
            out.write_str(kw);
        }

        if self.nullable {
            out.write_str(" NULL");
        } else {
            out.write_str(" NOT NULL");
        }

        if let Some(default) = &self.default {
            out.write_str(" DEFAULT ");
            default.write_sql(dialect, out)?;
        }

        if let Some(check) = &self.check {
            out.write_str(" CHECK (");
            check.write_sql(dialect, out)?;
            out.write(')');
        }

        if let Some(comment) = &self.comment
            && config.column_features.features.contains(dialects::abc::ColumnFeatureFlags::COMMENT)
        {
            out.write_str(" COMMENT ");
            dialect.write_string_literal(out, comment);
        }

        if let Some(extra) = &self.extra {
            out.write(' ');
            out.write_str(extra);
        }

        Ok(())
    }
}

impl super::WriteSQL for ddl::Constraint {
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), error::Error> {
        if let Some(name) = self.name() {
            out.write_str("CONSTRAINT ");
            dialect.write_identifier(out, name);
            out.write(' ');
        }

        match self {
            Self::Unique(c) => {
                out.write_str("UNIQUE (");
                super::write_identifiers(
                    dialect,
                    out,
                    c.columns.iter().map(arcstr::ArcStr::as_str),
                    ", ",
                );
                out.write(')');
            }
            Self::PrimaryKey(c) => {
                out.write_str("PRIMARY KEY (");
                super::write_identifiers(
                    dialect,
                    out,
                    c.columns.iter().map(arcstr::ArcStr::as_str),
                    ", ",
                );
                out.write(')');
            }
            Self::ForeignKey(c) => {
                out.write_str("FOREIGN KEY (");
                super::write_identifiers(
                    dialect,
                    out,
                    c.columns.iter().map(arcstr::ArcStr::as_str),
                    ", ",
                );
                out.write_str(") REFERENCES ");
                c.references.write_sql(dialect, out)?;
                out.write_str(" (");
                super::write_identifiers(
                    dialect,
                    out,
                    c.ref_columns.iter().map(arcstr::ArcStr::as_str),
                    ", ",
                );
                out.write(')');

                let supports_actions = dialect.config().referential_action;

                if let Some(action) = c.on_delete {
                    if !supports_actions {
                        return Err(error::Error::write_sql_error(
                            "ON DELETE referential action is not supported by this dialect",
                        ));
                    }
                    out.write_str(" ON DELETE ");
                    out.write_str(action.into());
                }

                if let Some(action) = c.on_update {
                    if !supports_actions {
                        return Err(error::Error::write_sql_error(
                            "ON UPDATE referential action is not supported by this dialect",
                        ));
                    }
                    out.write_str(" ON UPDATE ");
                    out.write_str(action.into());
                }
            }
            Self::Check(c) => {
                out.write_str("CHECK (");
                c.expression.write_sql(dialect, out)?;
                out.write(')');
            }
        }

        Ok(())
    }
}

impl super::WriteSQL for ddl::CreateTable {
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), error::Error> {
        let features = dialect.create_table_features(&self.name, self.if_not_exists)?;

        let temporary = if self.temporary {
            let Some(kw) = features.temporary else {
                return Err(error::Error::write_sql_error(
                    "temporary tables are not supported by this dialect",
                ));
            };
            Some(kw)
        } else {
            None
        };

        if self.if_not_exists
            && let dialects::abc::CreateTableIfNotExists::WrapBy(start, _) = &features.if_not_exists
        {
            out.write_str(start.as_str());
        }

        out.write_str("CREATE ");

        if let Some(kw) = temporary {
            out.write_str(kw);
            out.write(' ');
        }

        out.write_str("TABLE ");

        if self.if_not_exists
            && matches!(features.if_not_exists, dialects::abc::CreateTableIfNotExists::Standard)
        {
            out.write_str("IF NOT EXISTS ");
        }

        self.name.write_sql(dialect, out)?;

        out.write_str(" (");
        for (index, column) in self.columns.iter().enumerate() {
            if index > 0 {
                out.write_str(", ");
            }
            column.write_sql(dialect, out)?;
        }
        for constraint in &self.constraints {
            out.write_str(", ");
            constraint.write_sql(dialect, out)?;
        }
        out.write(')');

        if let Some(comment) = &self.comment
            && features.comment
        {
            out.write_str(" COMMENT ");
            dialect.write_string_literal(out, comment);
        }

        if let Some(extra) = &self.extra {
            out.write(' ');
            out.write_str(extra);
        }

        if self.if_not_exists
            && let dialects::abc::CreateTableIfNotExists::WrapBy(_, end) = &features.if_not_exists
        {
            out.write_str(end.as_str());
        }

        Ok(())
    }
}

/// Writes MsSQL `EXEC sp_rename '<obj>', '<to_name>'[, <objtype>]`.
fn write_mssql_sp_rename<W: super::SQLWriter>(
    dialect: &dialects::Dialect,
    out: &mut W,
    table_name: &expr::Ident,
    target: Option<&str>,
    to_name: &str,
    objtype: Option<&str>,
) -> Result<(), error::Error> {
    let mut obj_name = String::new();
    for (index, part) in table_name.parts().iter().enumerate() {
        if index > 0 {
            obj_name.push('.');
        }
        match part {
            expr::IdentPart::Quote(s) => dialect.write_identifier(&mut obj_name, s),
            expr::IdentPart::Unquote(s) => obj_name.push_str(s),
            expr::IdentPart::Asterisk => {
                return Err(error::Error::write_sql_error("invalid table name `*`"));
            }
        }
    }
    if let Some(col) = target {
        obj_name.push('.');
        dialect.write_identifier(&mut obj_name, col);
    }

    out.write_str("EXEC sp_rename ");
    dialect.write_string_literal(out, &obj_name);
    out.write_str(", ");
    dialect.write_string_literal(out, to_name);
    if let Some(kind) = objtype {
        out.write_str(", ");
        out.write_str(kind);
    }
    Ok(())
}

impl super::WriteSQL for ddl::AlterIndex {
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), error::Error> {
        let features = &dialect.config().alter_index_features;

        match self {
            Self::Rename(c) => match &features.rename {
                dialects::abc::AlterIndexRenameSyntax::Unsupported => {
                    Err(error::Error::write_sql_error(
                        "ALTER INDEX ... RENAME is not supported by this dialect",
                    ))
                }
                dialects::abc::AlterIndexRenameSyntax::Template(tmpl) => {
                    if tmpl.is_empty() {
                        return Err(error::Error::write_sql_error(
                            "ALTER INDEX ... RENAME is not supported by this dialect",
                        ));
                    }
                    tmpl.write_to_result(out, |key, out| match key {
                        "name" => {
                            dialect.write_identifier(out, &c.name);
                            Ok(())
                        }
                        "table" => super::WriteSQL::write_sql(&c.table_name, dialect, out),
                        "to_name" => {
                            dialect.write_identifier(out, &c.to_name);
                            Ok(())
                        }
                        _ => unreachable!("invalid key - AlterIndex rename template"),
                    })
                }
                dialects::abc::AlterIndexRenameSyntax::MsSqlSpRename => write_mssql_sp_rename(
                    dialect,
                    out,
                    &c.table_name,
                    Some(&c.name),
                    &c.to_name,
                    Some("'INDEX'"),
                ),
            },
            Self::Rebuild(c) => {
                let tmpl = &features.rebuild.template;
                if tmpl.is_empty() {
                    return Err(error::Error::write_sql_error(
                        "ALTER INDEX ... REBUILD is not supported by this dialect",
                    ));
                }

                tmpl.write_to_result(out, |key, out| match key {
                    "name" => {
                        dialect.write_identifier(out, &c.name);
                        Ok(())
                    }
                    "table" => super::WriteSQL::write_sql(&c.table_name, dialect, out),
                    "online" => {
                        if c.online {
                            out.write_str(features.rebuild.online);
                        }
                        Ok(())
                    }
                    _ => unreachable!("invalid key - AlterIndex rebuild template"),
                })
            }
        }
    }
}

impl super::WriteSQL for ddl::AlterTable {
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), error::Error> {
        let features = &dialect.config().alter_table_features;

        match self {
            Self::AddColumn(c) => {
                out.write_str("ALTER TABLE ");
                c.table_name.write_sql(dialect, out)?;
                if features.add_column_keyword {
                    out.write_str(" ADD COLUMN ");
                } else {
                    out.write_str(" ADD ");
                }
                c.column.write_sql(dialect, out)?;
            }
            Self::DropColumn(c) => {
                out.write_str("ALTER TABLE ");
                c.table_name.write_sql(dialect, out)?;
                out.write_str(" DROP COLUMN ");
                dialect.write_identifier(out, &c.name);
            }
            Self::RenameTable(c) => match features.rename_syntax {
                dialects::abc::AlterTableRenameSyntax::Standard => {
                    out.write_str("ALTER TABLE ");
                    c.table_name.write_sql(dialect, out)?;
                    out.write_str(" RENAME TO ");
                    dialect.write_identifier(out, &c.name);
                }
                dialects::abc::AlterTableRenameSyntax::MsSqlSpRename => {
                    write_mssql_sp_rename(dialect, out, &c.table_name, None, &c.name, None)?;
                }
            },
            Self::RenameColumn(c) => match features.rename_syntax {
                dialects::abc::AlterTableRenameSyntax::Standard => {
                    out.write_str("ALTER TABLE ");
                    c.table_name.write_sql(dialect, out)?;
                    out.write_str(" RENAME COLUMN ");
                    dialect.write_identifier(out, &c.from_name);
                    out.write_str(" TO ");
                    dialect.write_identifier(out, &c.to_name);
                }
                dialects::abc::AlterTableRenameSyntax::MsSqlSpRename => {
                    write_mssql_sp_rename(
                        dialect,
                        out,
                        &c.table_name,
                        Some(&c.from_name),
                        &c.to_name,
                        Some("'COLUMN'"),
                    )?;
                }
            },
            Self::AddConstraint(c) => {
                let (flag, kind_name) = match &*c.constraint {
                    ddl::Constraint::Unique(_) => {
                        (dialects::abc::AlterTableConstraintFlags::UNIQUE, "UNIQUE")
                    }
                    ddl::Constraint::PrimaryKey(_) => {
                        (dialects::abc::AlterTableConstraintFlags::PRIMARY_KEY, "PRIMARY KEY")
                    }
                    ddl::Constraint::ForeignKey(_) => {
                        (dialects::abc::AlterTableConstraintFlags::FOREIGN_KEY, "FOREIGN KEY")
                    }
                    ddl::Constraint::Check(_) => {
                        (dialects::abc::AlterTableConstraintFlags::CHECK, "CHECK")
                    }
                };
                if !features.add_constraints.contains(flag) {
                    return Err(error::Error::write_sql_error(format!(
                        "ADD {kind_name} constraint in ALTER TABLE is not supported by this dialect"
                    )));
                }

                out.write_str("ALTER TABLE ");
                c.table_name.write_sql(dialect, out)?;
                out.write_str(" ADD ");
                c.constraint.write_sql(dialect, out)?;
            }
            Self::DropConstraint(c) => {
                if !features.drop_constraint {
                    return Err(error::Error::write_sql_error(
                        "DROP CONSTRAINT in ALTER TABLE is not supported by this dialect",
                    ));
                }

                out.write_str("ALTER TABLE ");
                c.table_name.write_sql(dialect, out)?;
                out.write_str(" DROP CONSTRAINT ");
                dialect.write_identifier(out, &c.name);
            }
        }

        Ok(())
    }
}

impl super::WriteSQL for ddl::CreateType {
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), error::Error> {
        let features = &dialect.config().create_type_features;

        if features.alias.is_empty() && features.r#enum.is_empty() && features.r#struct.is_empty() {
            return Err(error::Error::write_sql_error(
                "CREATE TYPE is not supported by this dialect",
            ));
        }

        match &self.data_type {
            ddl::CreateTypeDataType::Type(dt) => {
                if features.alias.is_empty() {
                    return Err(error::Error::write_sql_error(
                        "type alias in CREATE TYPE is not supported by this dialect",
                    ));
                }

                features.alias.write_to_result(
                    out,
                    // "name", "type"
                    |key, out| match key {
                        "name" => self.name.write_sql(dialect, out),
                        "type" => dt.write_sql(dialect, out),
                        _ => unreachable!("invalid key - CreateType alias template"),
                    },
                )?;
            }
            ddl::CreateTypeDataType::Enum(values) => {
                if features.r#enum.is_empty() {
                    return Err(error::Error::write_sql_error(
                        "ENUM in CREATE TYPE is not supported by this dialect",
                    ));
                }

                features.r#enum.write_to_result(
                    out,
                    // "name", "values", "max_len"
                    |key, out| match key {
                        "name" => self.name.write_sql(dialect, out),
                        "values" => {
                            for (index, val) in values.iter().enumerate() {
                                if index > 0 {
                                    out.write_str(", ");
                                }
                                dialect.write_string_literal(out, val);
                            }
                            Ok(())
                        }
                        "max_len" => {
                            let max_len =
                                values.iter().map(arcstr::ArcStr::len).max().unwrap_or(1).max(1);
                            out.write_int(max_len);
                            Ok(())
                        }
                        _ => unreachable!("invalid key - CreateType enum template"),
                    },
                )?;
            }
            ddl::CreateTypeDataType::Struct(fields) => {
                if features.r#struct.is_empty() {
                    return Err(error::Error::write_sql_error(
                        "STRUCT in CREATE TYPE is not supported by this dialect",
                    ));
                }

                features.r#struct.write_to_result(
                    out,
                    // "name", "fields"
                    |key, out| match key {
                        "name" => self.name.write_sql(dialect, out),
                        "fields" => {
                            for (index, (field_name, field_type)) in fields.iter().enumerate() {
                                if index > 0 {
                                    out.write_str(", ");
                                }
                                dialect.write_identifier(out, field_name);
                                out.write(' ');
                                field_type.write_sql(dialect, out)?;
                            }
                            Ok(())
                        }
                        _ => unreachable!("invalid key - CreateType struct template"),
                    },
                )?;
            }
        }

        Ok(())
    }
}

impl super::WriteSQL for ddl::DropType {
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), error::Error> {
        let features = &dialect.config().drop_type_features;

        if matches!(features.r#type, dialects::abc::DropTypeKind::Unsupported)
            && matches!(features.r#enum, dialects::abc::DropTypeKind::Unsupported)
            && matches!(features.r#struct, dialects::abc::DropTypeKind::Unsupported)
        {
            return Err(error::Error::write_sql_error(
                "DROP TYPE is not supported by this dialect",
            ));
        }

        let (kind_target, kind_label) = match self.kind {
            ddl::DropTypeDataType::Type => (&features.r#type, "TYPE"),
            ddl::DropTypeDataType::Enum => (&features.r#enum, "ENUM"),
            ddl::DropTypeDataType::Struct => (&features.r#struct, "STRUCT"),
        };

        match kind_target {
            dialects::abc::DropTypeKind::Unsupported => {
                return Err(error::Error::write_sql_error(format!(
                    "{kind_label} in DROP TYPE is not supported by this dialect"
                )));
            }
            dialects::abc::DropTypeKind::Domain => {
                out.write_str("DROP DOMAIN ");
            }
            dialects::abc::DropTypeKind::Type => {
                out.write_str("DROP TYPE ");
            }
        }

        if self.if_exists {
            out.write_str("IF EXISTS ");
        }
        self.name.write_sql(dialect, out)?;

        match self.behavior {
            None => {}
            Some(ddl::DropBehavior::Cascade) => match features.cascade {
                Some(kw) => {
                    out.write(' ');
                    out.write_str(kw);
                }
                None => {
                    return Err(error::Error::write_sql_error(
                        "CASCADE in DROP TYPE is not supported by this dialect",
                    ));
                }
            },
            Some(ddl::DropBehavior::Restrict) => {
                if !features.restrict {
                    return Err(error::Error::write_sql_error(
                        "RESTRICT in DROP TYPE is not supported by this dialect",
                    ));
                }
                out.write_str(" RESTRICT");
            }
        };

        Ok(())
    }
}

#[inline(always)]
fn write_sequence_options<W: super::SQLWriter>(
    out: &mut W,
    increment_by: Option<i64>,
    min_value: Option<i64>,
    max_value: Option<i64>,
    cycle: Option<bool>,
    keyword_spacing: bool,
) {
    if let Some(increment) = increment_by {
        out.write_str(" INCREMENT BY ");
        out.write_int(increment);
    }
    if let Some(min) = min_value {
        out.write_str(" MINVALUE ");
        out.write_int(min);
    }
    if let Some(max) = max_value {
        out.write_str(" MAXVALUE ");
        out.write_int(max);
    }
    match cycle {
        Some(true) => out.write_str(" CYCLE"),
        Some(false) => {
            out.write_str(if keyword_spacing { " NO CYCLE" } else { " NOCYCLE" });
        }
        None => {}
    }
}

impl super::WriteSQL for ddl::CreateSequence {
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), error::Error> {
        let Some(features) = dialect.create_sequence_features(&self.name, self.if_not_exists)?
        else {
            return Err(error::Error::write_sql_error(
                "CREATE SEQUENCE is not supported by this dialect",
            ));
        };

        if self.if_not_exists
            && let dialects::abc::CreateSequenceIfNotExists::WrapBy(start, _) =
                &features.if_not_exists
        {
            out.write_str(start.as_str());
        }

        out.write_str("CREATE SEQUENCE ");

        if self.if_not_exists
            && matches!(features.if_not_exists, dialects::abc::CreateSequenceIfNotExists::Standard)
        {
            out.write_str("IF NOT EXISTS ");
        }

        self.name.write_sql(dialect, out)?;

        if let Some(start) = self.start_with {
            out.write_str(" START WITH ");
            out.write_int(start);
        }

        write_sequence_options(
            out,
            self.increment_by,
            self.min_value,
            self.max_value,
            self.cycle,
            features.keyword_spacing,
        );

        if let Some(extra) = &self.extra {
            out.write(' ');
            out.write_str(extra);
        }

        if self.if_not_exists
            && let dialects::abc::CreateSequenceIfNotExists::WrapBy(_, end) =
                &features.if_not_exists
        {
            out.write_str(end.as_str());
        }

        Ok(())
    }
}

impl super::WriteSQL for ddl::AlterSequence {
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), error::Error> {
        let Some(features) = dialect.alter_sequence_features(&self.name, self.if_exists)? else {
            return Err(error::Error::write_sql_error(
                "ALTER SEQUENCE is not supported by this dialect",
            ));
        };

        if self.if_exists
            && let dialects::abc::AlterSequenceIfExists::WrapBy(start, _) = &features.if_exists
        {
            out.write_str(start.as_str());
        }

        out.write_str("ALTER SEQUENCE ");

        if self.if_exists
            && matches!(features.if_exists, dialects::abc::AlterSequenceIfExists::Standard)
        {
            out.write_str("IF EXISTS ");
        }

        self.name.write_sql(dialect, out)?;

        write_sequence_options(
            out,
            self.increment_by,
            self.min_value,
            self.max_value,
            self.cycle,
            features.keyword_spacing,
        );

        if let Some(start) = self.start_with {
            out.write(' ');
            out.write_str(features.restart_with);
            out.write(' ');
            out.write_int(start);
        }

        if let Some(extra) = &self.extra {
            out.write(' ');
            out.write_str(extra);
        }

        if self.if_exists
            && let dialects::abc::AlterSequenceIfExists::WrapBy(_, end) = &features.if_exists
        {
            out.write_str(end.as_str());
        }

        Ok(())
    }
}

impl super::WriteSQL for ddl::DropSequence {
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), error::Error> {
        if !dialect.config().drop_sequence {
            return Err(error::Error::write_sql_error(
                "DROP SEQUENCE is not supported by this dialect",
            ));
        }

        out.write_str("DROP SEQUENCE ");

        if self.if_exists {
            out.write_str("IF EXISTS ");
        }

        self.name.write_sql(dialect, out)?;

        Ok(())
    }
}

impl super::WriteSQL for ddl::AlterType {
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), error::Error> {
        let features = &dialect.config().alter_type_features;

        match self {
            Self::Rename(c) => match &features.rename {
                dialects::abc::AlterTypeRenameSyntax::Unsupported => {
                    Err(error::Error::write_sql_error(
                        "ALTER TYPE ... RENAME is not supported by this dialect",
                    ))
                }
                dialects::abc::AlterTypeRenameSyntax::Template(tmpl) => {
                    if tmpl.is_empty() {
                        return Err(error::Error::write_sql_error(
                            "ALTER TYPE ... RENAME is not supported by this dialect",
                        ));
                    }

                    tmpl.write_to_result(out, |key, out| match key {
                        "name" => {
                            c.name.write_sql(dialect, out)?;
                            Ok(())
                        }
                        "to_name" => {
                            dialect.write_identifier(out, &c.to_name);
                            Ok(())
                        }
                        _ => unreachable!("invalid key - AlterType rename template"),
                    })
                }
                dialects::abc::AlterTypeRenameSyntax::MsSqlSpRename => write_mssql_sp_rename(
                    dialect,
                    out,
                    &c.name,
                    None,
                    &c.to_name,
                    Some("'USERDATATYPE'"),
                ),
            },

            Self::AddValue(c) => {
                if !features.add_value {
                    return Err(error::Error::write_sql_error(
                        "ALTER TYPE ... ADD VALUE is not supported by this dialect",
                    ));
                }

                out.write_str("ALTER TYPE ");
                c.name.write_sql(dialect, out)?;
                out.write_str(" ADD VALUE ");
                dialect.write_string_literal(out, &c.value);

                if let Some(position) = &c.position {
                    match position {
                        ddl::AlterTypeValuePosition::Before(value) => {
                            out.write_str(" BEFORE ");
                            dialect.write_string_literal(out, value);
                        }
                        ddl::AlterTypeValuePosition::After(value) => {
                            out.write_str(" AFTER ");
                            dialect.write_string_literal(out, value);
                        }
                    }
                }

                Ok(())
            }

            Self::RenameValue(c) => {
                if !features.rename_value {
                    return Err(error::Error::write_sql_error(
                        "ALTER TYPE ... RENAME VALUE is not supported by this dialect",
                    ));
                }

                out.write_str("ALTER TYPE ");
                c.name.write_sql(dialect, out)?;
                out.write_str(" RENAME VALUE ");
                dialect.write_string_literal(out, &c.old_value);
                out.write_str(" TO ");
                dialect.write_string_literal(out, &c.new_value);

                Ok(())
            }
        }
    }
}
