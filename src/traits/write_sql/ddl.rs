use crate::ast::ddl;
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
