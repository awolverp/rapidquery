use crate::ast::data_type;

use crate::dialect;
use crate::dialect::DialectExt;

impl super::WriteSQL for data_type::DataType {
    type Error = crate::error::RenderError;

    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialect::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        let raw = self.as_str();

        match dialect.supports_data_type(raw) {
            dialect::abc::DataTypeResult::Supported => {
                out.write_str(raw);
                Ok(())
            }
            dialect::abc::DataTypeResult::Modified(x) => {
                out.write_str(x.as_str());
                Ok(())
            }
            dialect::abc::DataTypeResult::Unsupported => {
                Err(crate::error::RenderError::unsupported_data_type(raw))
            }
        }
    }
}
