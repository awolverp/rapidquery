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
    uuid: template::Template::new("'{}'"),
    bytes: template::Template::new("0x{}"),
    array: template::Template::empty(),
    null_treatment: abc::NullTreatment::Postfix,
    function_filter: abc::FunctionFilter::Unsupported,
    is_distinct_from: abc::IsDistinctFrom::Standard,
    cast_syntax: abc::CastSyntax::CastFunction,
    trim_syntax: abc::TrimSyntax::SqlFrom,

    create_schema_features: abc::CreateSchemaFeaturesFlag::all()
        .difference(abc::CreateSchemaFeaturesFlag::IF_NOT_EXISTS),
    drop_schema_features: abc::DropSchemaFeaturesFlag::all()
        .difference(abc::DropSchemaFeaturesFlag::BEHAVIOR),

    create_index_features: abc::CreateIndexFeatures {
        if_not_exists: false,
        column_order: true,
        expressions: false,
        partial: true,
        include: true,
        index_type: abc::IndexTypePlacement::Unsupported,
    },
    alter_type_features: abc::AlterTypeFeatures {
        rename: abc::AlterTypeRenameSyntax::MsSqlSpRename,
        add_value: false,
        rename_value: false,
    },
    alter_index_features: abc::AlterIndexFeatures {
        rename: abc::AlterIndexRenameSyntax::MsSqlSpRename,
        rebuild: abc::AlterIndexRebuildFeatures {
            template: template::Template::new("ALTER INDEX {name} ON {table} REBUILD{online}"),
            online: " WITH (ONLINE = ON)",
        },
    },
    drop_index_features: abc::DropIndexFeatures {
        if_exists: true,
        cascade: false,
        restrict: false,
        table: abc::DropIndexTable::On,
    },

    drop_table_features: abc::DropTableFeatures { if_exists: true, cascade: None, restrict: false },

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
    create_type_features: abc::CreateTypeFeatures {
        alias: template::Template::new("CREATE TYPE {name} FROM {type}"),
        r#enum: template::Template::empty(),
        r#struct: template::Template::empty(),
    },
    drop_type_features: abc::DropTypeFeatures {
        r#type: abc::DropTypeKind::Type,
        r#enum: abc::DropTypeKind::Unsupported,
        r#struct: abc::DropTypeKind::Unsupported,
        cascade: None,
        restrict: false,
    },
    drop_sequence: true,
};

impl MsSQL {
    /// Builds `IF OBJECT_ID(N'...', <object_type>) IS [NOT] NULL BEGIN ...; END;` wrapper strings.
    fn object_id_wrap_by(
        &self,
        name: &crate::ast::expr::Ident,
        object_type: &str,
        object_kind: &str,
        check_is_null: bool,
    ) -> crate::error::Result<(String, String)> {
        use abc::DialectExt;

        let mut ident = String::new();
        for (index, part) in name.parts().iter().enumerate() {
            if index > 0 {
                ident.push('.');
            }
            match part {
                crate::ast::expr::IdentPart::Quote(s) | crate::ast::expr::IdentPart::Unquote(s) => {
                    // MsSQL expects a string literal for `OBJECT_ID`, not bracketed identifiers.
                    ident.push_str(s);
                }
                crate::ast::expr::IdentPart::Asterisk => {
                    return Err(crate::error::Error::write_sql_error(format!(
                        "invalid {object_kind} name `*`"
                    )));
                }
            }
        }

        let mut start = String::from("IF OBJECT_ID(");
        self.write_string_literal(&mut start, &ident);
        start.push_str(", ");
        start.push_str(object_type);
        start.push_str(if check_is_null { ") IS NULL BEGIN " } else { ") IS NOT NULL BEGIN " });

        Ok((start, String::from("; END;")))
    }
}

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

    fn create_table_features(
        &self,
        name: &crate::ast::expr::Ident,
        if_not_exists: bool,
    ) -> crate::error::Result<crate::dialects::abc::CreateTableFeatures> {
        let if_not_exists_enum = if if_not_exists {
            let (start, end) = self.object_id_wrap_by(name, "'U'", "table", true)?;
            abc::CreateTableIfNotExists::WrapBy(start, end)
        } else {
            abc::CreateTableIfNotExists::Standard
        };

        Ok(abc::CreateTableFeatures {
            temporary: None,
            comment: false,
            if_not_exists: if_not_exists_enum,
        })
    }

    fn create_sequence_features(
        &self,
        name: &crate::ast::expr::Ident,
        if_not_exists: bool,
    ) -> crate::error::Result<Option<abc::CreateSequenceFeatures>> {
        let if_not_exists_enum = if if_not_exists {
            let (start, end) = self.object_id_wrap_by(name, "'SO'", "sequence", true)?;
            abc::CreateSequenceIfNotExists::WrapBy(start, end)
        } else {
            abc::CreateSequenceIfNotExists::Standard
        };

        Ok(Some(abc::CreateSequenceFeatures {
            keyword_spacing: true,
            if_not_exists: if_not_exists_enum,
        }))
    }

    fn alter_sequence_features(
        &self,
        name: &crate::ast::expr::Ident,
        if_exists: bool,
    ) -> crate::error::Result<Option<abc::AlterSequenceFeatures>> {
        let if_exists_enum = if if_exists {
            let (start, end) = self.object_id_wrap_by(name, "'SO'", "sequence", false)?;
            abc::AlterSequenceIfExists::WrapBy(start, end)
        } else {
            abc::AlterSequenceIfExists::Standard
        };

        Ok(Some(abc::AlterSequenceFeatures {
            keyword_spacing: true,
            restart_with: "RESTART WITH",
            if_exists: if_exists_enum,
        }))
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
