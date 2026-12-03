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
        dialect.drop_schema(self.if_exists, self.behavior.as_ref())?;

        out.write_str("DROP SCHEMA ");
        if self.if_exists {
            out.write_str("IF EXISTS ");
        }
        dialect.write_identifier(out, &self.name);

        if let Some(x) = self.behavior {
            out.write(' ');
            out.write_str(x.into());
        }

        Ok(())
    }
}
