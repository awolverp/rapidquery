use rapidquery_internal::template;

use crate::error;

use super::abc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SQLite;

const CONFIG: abc::Config = abc::Config {
    placeholder: template::Template::new("?"),
    identifier: template::Template::new("\"{double}\""),
    boolean_format: abc::BooleanFormat::Integer,
    string: template::Template::new("'{single}'"),
    uuid: None,
    bytes: template::Template::new("X'{}'"),
    array: None,
    null_treatment: abc::NullTreatment::Unsupported,
    function_filter: abc::FunctionFilter::OutsideFilter { requires_where: true },
    is_distinct_from: abc::IsDistinctFrom::Standard,
    cast_syntax: abc::CastSyntax::CastFunction,
    trim_syntax: abc::TrimSyntax::Function { supports_characters: true },
};

impl abc::DialectExt for SQLite {
    #[inline(always)]
    fn name(&self) -> &'static str {
        "sqlite"
    }

    #[inline(always)]
    fn config(&self) -> &'static abc::Config {
        &CONFIG
    }

    // SQLite doesn't care about types

    #[inline]
    fn binary_operator_syntax<'a>(
        &self,
        operator: &'a crate::ast::expr::BinaryOperator,
    ) -> crate::dialects::abc::BinaryOperatorSyntax<'a> {
        match operator {
            crate::ast::expr::BinaryOperator::BitXor => abc::BinaryOperatorSyntax::Unsupported,
            _ => abc::BinaryOperatorSyntax::Infix(operator.as_ref()),
        }
    }

    #[inline(never)]
    fn create_schema_features(
        &self,
        _name: &str,
        _if_not_exists: bool,
    ) -> crate::error::Result<crate::dialects::abc::CreateSchemaFeatures> {
        Err(error::Error::write_sql_error("CREATE SCHEMA is not supported by this dialect"))
    }

    #[inline(never)]
    fn drop_schema(
        &self,
        _if_exists: bool,
        _behavior: Option<&crate::ast::ddl::DropSchemaBehavior>,
    ) -> crate::error::Result<()> {
        Err(error::Error::write_sql_error("DROP SCHEMA is not supported by this dialect"))
    }
}
