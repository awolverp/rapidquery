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
        let features = dialect.create_schema_features(self.name.as_str(), self.if_not_exists)?;

        if self.if_not_exists
            && let dialects::abc::CreateSchemaIfNotExists::WrapBy(start, _) =
                &features.if_not_exists
        {
            out.write_str(start.as_str());
        }

        out.write_str("CREATE SCHEMA ");

        if self.if_not_exists
            && matches!(features.if_not_exists, dialects::abc::CreateSchemaIfNotExists::Standard)
        {
            out.write_str("IF NOT EXISTS ");
        }

        dialect.write_identifier(out, &self.name);

        if let Some(auth) = &self.authorization {
            if !features.authorization {
                return Err(error::Error::write_sql_error(
                    "AUTHORIZATION in CREATE SCHEMA is not supported by this dialect",
                ));
            }

            out.write_str(" AUTHORIZATION ");
            dialect.write_identifier(out, auth);
        }

        if self.if_not_exists
            && let dialects::abc::CreateSchemaIfNotExists::WrapBy(_, end) = &features.if_not_exists
        {
            out.write_str(end.as_str());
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
        let config = dialect.config();

        match config.drop_schema_features {
            dialects::abc::DropSchemaFeatures::Unsupported => {
                Err(error::Error::write_sql_error("DROP SCHEMA is not supported by this dialect"))
            }
            dialects::abc::DropSchemaFeatures::Supported { if_exists, behavior } => {
                out.write_str("DROP SCHEMA ");

                if self.if_exists {
                    if !if_exists {
                        return Err(error::Error::write_sql_error(
                            "IF EXISTS in DROP SCHEMA is not supported by this dialect",
                        ));
                    }

                    out.write_str("IF EXISTS ");
                }

                dialect.write_identifier(out, &self.name);

                if let Some(x) = self.behavior {
                    if !behavior {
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

        let using = match (&self.index_type, features.index_type) {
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

        match (features.table, &self.table_name) {
            (dialects::abc::DropIndexTable::NameOnly, None) => {
                dialect.write_identifier(out, &self.name);
            }
            (dialects::abc::DropIndexTable::NameOnly, Some(_)) => {
                // Ignore it
            }
            (dialects::abc::DropIndexTable::On, Some(table)) => {
                dialect.write_identifier(out, &self.name);
                out.write_str(" ON ");
                table.write_sql(dialect, out)?;
            }
            (dialects::abc::DropIndexTable::Qualified, Some(table)) => {
                table.write_sql(dialect, out)?;
                out.write('.');
                dialect.write_identifier(out, &self.name);
            }
            (
                dialects::abc::DropIndexTable::On | dialects::abc::DropIndexTable::Qualified,
                None,
            ) => {
                return Err(error::Error::write_sql_error(
                    "DROP INDEX requires table_name for this dialect",
                ));
            }
        }

        if let Some(behavior) = self.behavior {
            out.write(' ');
            out.write_str(behavior.into());
        }

        Ok(())
    }
}
