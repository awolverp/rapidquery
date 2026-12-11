//! Microsoft SQL Server (T-SQL) dialect configuration and [`abc::DialectExt`] implementation.

use rapidquery_internal::template;
use rapidquery_internal::write::RqWrite;

use super::abc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MsSQL;

const CONFIG: abc::Config = abc::Config {
    placeholder: template::Template::new("${}"),
    identifier: template::Template::new("[{bracket}]"),
    boolean_format: abc::BooleanFormat::Integer,
    string: template::Template::new("N'{single}'"),
    uuid: Some(template::Template::new("'{}'")),
    bytes: template::Template::new("0x{}"),
    array: None,
    null_treatment: abc::NullTreatment::Postfix,
    function_filter: abc::FunctionFilter::Unsupported,
    is_distinct_from: abc::IsDistinctFrom::Standard,
    cast_syntax: abc::CastSyntax::CastFunction,
    trim_syntax: abc::TrimSyntax::SqlFrom,
    drop_schema_features: abc::DropSchemaFeatures::Supported { if_exists: true, behavior: false },
    create_index_features: abc::CreateIndexFeatures {
        if_not_exists: false,
        column_order: true,
        expressions: false,
        partial: true,
        include: true,
        index_type: abc::IndexTypePlacement::Unsupported,
    },
    drop_index_features: abc::DropIndexFeatures {
        if_exists: true,
        cascade: false,
        restrict: false,
        table: abc::DropIndexTable::On,
    },
    column_features: abc::ColumnFeatures {
        auto_increment: Some("IDENTITY(1,1)"),
        features: abc::ColumnFeatureFlags::empty(),
    },
    referential_action: true,
    alter_table_features: abc::AlterTableFeatures {
        add_column_keyword: false,
        rename_syntax: abc::AlterTableRenameSyntax::MsSqlSpRename,
        add_constraints: abc::AlterTableConstraintFlags::all(),
        drop_constraint: true,
    },
};

impl abc::DialectExt for MsSQL {
    #[inline(always)]
    fn name(&self) -> &'static str {
        "mssql"
    }

    #[inline(always)]
    fn config(&self) -> &'static abc::Config {
        &CONFIG
    }

    fn supports_data_type(&self, raw: &str) -> abc::DataTypeResult {
        let (kind, is_parameterized) = abc::detect_data_type_kind::<DataTypeKind>(raw);

        match kind {
            DataTypeKind::Supported => abc::DataTypeResult::Supported,
            DataTypeKind::Integer => abc::DataTypeResult::Modified(String::from("INT")),
            DataTypeKind::Double => abc::DataTypeResult::Modified(String::from("FLOAT")),
            DataTypeKind::Uuid => abc::DataTypeResult::Modified(String::from("UNIQUEIDENTIFIER")),
            DataTypeKind::Timestamp => abc::DataTypeResult::Modified(String::from("DATETIME")),
            DataTypeKind::TimestampTz => {
                abc::DataTypeResult::Modified(String::from("DATETIMEOFFSET"))
            }
            DataTypeKind::Boolean => abc::DataTypeResult::Modified(String::from("BIT")),
            DataTypeKind::Blob => abc::DataTypeResult::Modified(
                raw.to_ascii_uppercase().replacen("BLOB", "BINARY", 1),
            ),
            DataTypeKind::String => {
                if is_parameterized {
                    abc::DataTypeResult::Modified(
                        raw.to_ascii_uppercase().replacen("STRING", "VARCHAR", 1),
                    )
                } else {
                    abc::DataTypeResult::Modified(String::from("TEXT"))
                }
            }
            DataTypeKind::Decimal if !is_parameterized => {
                abc::DataTypeResult::Modified(String::from("FLOAT"))
            }

            _ => abc::DataTypeResult::Unsupported,
        }
    }

    #[inline]
    fn write_bits<W: RqWrite>(&self, writer: &mut W, bits: i64) -> crate::error::Result<()> {
        if bits == 1 {
            writer.write('1');
            Ok(())
        } else if bits == 0 {
            writer.write('0');
            Ok(())
        } else {
            Err(crate::error::Error::write_sql_error("mssql only supports 1 or 0 for bit literals"))
        }
    }

    #[inline]
    fn binary_operator_syntax<'a>(
        &self,
        operator: &'a crate::ast::expr::BinaryOperator,
    ) -> crate::dialects::abc::BinaryOperatorSyntax<'a> {
        match operator {
            crate::ast::expr::BinaryOperator::BitAnd => abc::BinaryOperatorSyntax::Unsupported,
            crate::ast::expr::BinaryOperator::BitOr => abc::BinaryOperatorSyntax::Unsupported,
            crate::ast::expr::BinaryOperator::StringConcat => abc::BinaryOperatorSyntax::Infix("+"),
            _ => abc::BinaryOperatorSyntax::Infix(operator.as_ref()),
        }
    }

    fn create_schema_features(
        &self,
        name: &str,
        if_not_exists: bool,
    ) -> crate::error::Result<crate::dialects::abc::CreateSchemaFeatures> {
        let mut if_not_exists_enum: abc::CreateSchemaIfNotExists =
            abc::CreateSchemaIfNotExists::Standard;

        if if_not_exists {
            let mut f = String::from("IF SCHEMA_ID(");
            self.write_string_literal(&mut f, name);
            f.push_str(") IS NULL EXEC('");

            if_not_exists_enum = abc::CreateSchemaIfNotExists::WrapBy(f, String::from("')"));
        }

        Ok(abc::CreateSchemaFeatures { authorization: true, if_not_exists: if_not_exists_enum })
    }

    fn create_table_features(
        &self,
        name: &crate::ast::expr::Ident,
        if_not_exists: bool,
    ) -> crate::error::Result<crate::dialects::abc::CreateTableFeatures> {
        let mut if_not_exists_enum = abc::CreateTableIfNotExists::Standard;

        if if_not_exists {
            let mut ident = String::new();
            for (index, part) in name.parts().iter().enumerate() {
                if index > 0 {
                    ident.push('.');
                }
                match part {
                    crate::ast::expr::IdentPart::Quote(s) => {
                        // MsSQL expects string literal for OBJECT_ID function, not a identifier
                        let mut tmp = String::with_capacity(s.len());
                        self.write_string_literal(&mut tmp, s);
                        ident.push_str(&tmp[2..tmp.len() - 1]);
                    }
                    crate::ast::expr::IdentPart::Unquote(s) => ident.push_str(s),
                    crate::ast::expr::IdentPart::Asterisk => {
                        return Err(crate::error::Error::write_sql_error("invalid table name `*`"));
                    }
                }
            }

            let mut start = String::from("IF OBJECT_ID(");
            self.write_string_literal(&mut start, &ident);
            start.push_str(", 'U') IS NULL BEGIN ");

            if_not_exists_enum = abc::CreateTableIfNotExists::WrapBy(start, String::from("; END;"));
        }

        Ok(abc::CreateTableFeatures {
            temporary: None,
            comment: false,
            if_not_exists: if_not_exists_enum,
        })
    }
}

/// Represents data type family.
#[derive(Debug, Clone, Copy, strum::EnumString)]
#[strum(ascii_case_insensitive)]
enum DataTypeKind {
    /// Everything is supported since dialect supports user-defined/custom types
    #[strum(disabled)]
    Supported,

    /// Correct version is `int`
    #[strum(serialize = "integer")]
    Integer,

    /// Correct version is `float`
    #[strum(serialize = "double")]
    Double,

    /// Correct version is `float` (without parameters)
    #[strum(serialize = "decimal")]
    Decimal,

    /// Correct version is `uniqueidentifier`
    #[strum(serialize = "uuid")]
    Uuid,

    /// Correct version is `varchar`
    #[strum(serialize = "string")]
    String,

    /// Correct version is `datetime`
    #[strum(
        serialize = "timestamp",
        serialize = "timestamp without timezone",
        serialize = "timestamp without time zone"
    )]
    Timestamp,

    /// Correct version is `datetimeoffset`
    #[strum(
        serialize = "timestamptz",
        serialize = "timestamp with timezone",
        serialize = "timestamp with time zone"
    )]
    TimestampTz,

    /// Correct version is `bit`
    #[strum(serialize = "bool", serialize = "boolean")]
    Boolean,

    /// Correct version is `binary`
    #[strum(serialize = "blob")]
    Blob,

    #[strum(disabled)]
    Unsupported,
}

impl abc::DataTypeKindProtocol for DataTypeKind {
    fn array() -> Self {
        Self::Unsupported
    }

    fn interval() -> Self {
        Self::Unsupported
    }

    fn unknown() -> Self {
        // Custom types
        Self::Supported
    }
}
