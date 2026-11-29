use crate::ast::data_type;

use crate::dialects;
use crate::dialects::DialectExt;

impl super::WriteSQL for data_type::DataType {
    type Error = crate::error::RenderError;

    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        let raw = self.as_str();

        match dialect.supports_data_type(raw) {
            dialects::abc::DataTypeResult::Supported => {
                out.write_str(raw);
                Ok(())
            }
            dialects::abc::DataTypeResult::Modified(x) => {
                out.write_str(x.as_str());
                Ok(())
            }
            dialects::abc::DataTypeResult::Unsupported => {
                Err(crate::error::RenderError::unsupported_data_type(raw))
            }
        }
    }
}
