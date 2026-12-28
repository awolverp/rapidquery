//! MySQL SQL dialect configuration and [`abc::DialectExt`] implementation.

use rapidquery_internal::template;
use rapidquery_internal::write::RqWrite;

use super::abc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MySQL;

const CONFIG: abc::Config = abc::Config {
    placeholder: template::Template::new("?"),
    identifier: template::Template::new("`{backtick}`"),
    boolean_format: abc::BooleanFormat::Integer,
    string: template::Template::empty(),
    uuid: template::Template::new("'{}'"),
    bytes: template::Template::new("X'{}'"),
    array: template::Template::empty(),
    null_treatment: abc::NullTreatment::Unsupported,
    function_filter: abc::FunctionFilter::Unsupported,
    is_distinct_from: abc::IsDistinctFrom::NullSafeEqual,
    cast_syntax: abc::CastSyntax::CastFunction,
    trim_syntax: abc::TrimSyntax::Function { supports_characters: false },

    create_schema_features: abc::CreateSchemaFeaturesFlag::all()
        .difference(abc::CreateSchemaFeaturesFlag::AUTHORIZATION),
    drop_schema_features: abc::DropSchemaFeaturesFlag::all()
        .difference(abc::DropSchemaFeaturesFlag::BEHAVIOR),

    create_index_features: abc::CreateIndexFeatures {
        if_not_exists: false,
        column_order: true,
        expressions: true,
        partial: false,
        include: false,
        index_type: abc::IndexTypePlacement::AfterColumns,
    },
    alter_type_features: abc::AlterTypeFeatures {
        rename: abc::AlterTypeRenameSyntax::Unsupported,
        add_value: false,
        rename_value: false,
    },
    alter_index_features: abc::AlterIndexFeatures {
        rename: abc::AlterIndexRenameSyntax::Template(template::Template::new(
            "ALTER TABLE {table} RENAME INDEX {name} TO {to_name}",
        )),
        rebuild: abc::AlterIndexRebuildFeatures {
            template: template::Template::empty(),
            online: "",
        },
    },
    drop_index_features: abc::DropIndexFeatures {
        if_exists: false,
        cascade: false,
        restrict: false,
        table: abc::DropIndexTable::On,
    },

    drop_table_features: abc::DropTableFeatures {
        if_exists: true,
        cascade: Some("CASCADE"),
        restrict: true,
    },

    column_features: abc::ColumnFeatures {
        auto_increment: Some("AUTO_INCREMENT"),
        features: abc::ColumnFeatureFlags::GENERATED.union(abc::ColumnFeatureFlags::COMMENT),
    },
    referential_action: true,
    alter_table_features: abc::AlterTableFeatures {
        add_column_keyword: true,
        rename_syntax: abc::AlterTableRenameSyntax::Standard,
        add_constraints: abc::AlterTableConstraintFlags::all(),
        drop_constraint: false,
    },
    create_type_features: abc::CreateTypeFeatures {
        alias: template::Template::empty(),
        r#enum: template::Template::empty(),
        r#struct: template::Template::empty(),
    },
    drop_type_features: abc::DropTypeFeatures {
        r#type: abc::DropTypeKind::Unsupported,
        r#enum: abc::DropTypeKind::Unsupported,
        r#struct: abc::DropTypeKind::Unsupported,
        cascade: None,
        restrict: false,
    },
    drop_sequence: false,
};

impl abc::DialectExt for MySQL {
    #[inline(always)]
    fn name(&self) -> &'static str {
        "mysql"
    }

    #[inline(always)]
    fn config(&self) -> &'static abc::Config {
        &CONFIG
    }

    fn supports_data_type(&self, raw: &str) -> abc::DataTypeResult {
        let (kind, is_parameterized) = abc::detect_data_type_kind::<DataTypeKind>(raw);

        match kind {
            DataTypeKind::Supported => abc::DataTypeResult::Supported,
            DataTypeKind::String => {
                if is_parameterized {
                    abc::DataTypeResult::Modified(
                        raw.to_ascii_uppercase().replacen("STRING", "VARCHAR", 1),
                    )
                } else {
                    abc::DataTypeResult::Modified(String::from("TEXT"))
                }
            }
            DataTypeKind::Boolean => abc::DataTypeResult::Modified(String::from("TINYINT(1)")),
            DataTypeKind::TimestampWithTimezone => {
                abc::DataTypeResult::Modified(String::from("TIMESTAMP"))
            }
            _ => abc::DataTypeResult::Unsupported,
        }
    }

    #[inline(always)]
    fn write_string_literal<W: RqWrite>(&self, writer: &mut W, raw: &str) {
        // (MySQL-specific) Escape `\\`, `\'`, `\"`, `\n`, `\r` and `\Z` for 0x1A;
        // tab and other controls pass through.

        writer.write('\'');
        write_backslash_mysql(writer, raw);
        writer.write('\'');
    }

    #[inline(always)]
    fn write_bits<W: RqWrite>(&self, writer: &mut W, bits: i64) -> crate::error::Result<()> {
        writer.write_fmt(format_args!("{bits:#b}"));
        Ok(())
    }

    #[inline]
    fn binary_operator_syntax<'a>(
        &self,
        operator: &'a crate::ast::expr::BinaryOperator,
    ) -> crate::dialects::abc::BinaryOperatorSyntax<'a> {
        match operator {
            crate::ast::expr::BinaryOperator::StringConcat => {
                abc::BinaryOperatorSyntax::Function("CONCAT")
            }
            _ => abc::BinaryOperatorSyntax::Infix(operator.as_ref()),
        }
    }

    #[inline]
    fn create_table_features(
        &self,
        _name: &crate::ast::expr::Ident,
        _if_not_exists: bool,
    ) -> crate::error::Result<crate::dialects::abc::CreateTableFeatures> {
        Ok(abc::CreateTableFeatures {
            temporary: Some("TEMPORARY"),
            comment: true,
            if_not_exists: abc::CreateTableIfNotExists::Standard,
        })
    }

    #[inline]
    fn create_sequence_features(
        &self,
        _name: &crate::ast::expr::Ident,
        _if_not_exists: bool,
    ) -> crate::error::Result<Option<crate::dialects::abc::CreateSequenceFeatures>> {
        Ok(None)
    }
}

fn write_backslash_mysql<W: RqWrite>(writer: &mut W, string: &str) {
    abc::escaping::write_span_escapes(writer, string, |b| match b {
        b'\\' => abc::escaping::SpanEscape::Literal("\\\\"),
        b'\'' => abc::escaping::SpanEscape::Literal("\\'"),
        b'"' => abc::escaping::SpanEscape::Literal("\\\""),
        0 => abc::escaping::SpanEscape::Literal("\\0"),
        b'\n' => abc::escaping::SpanEscape::Literal("\\n"),
        b'\r' => abc::escaping::SpanEscape::Literal("\\r"),
        0x1a => abc::escaping::SpanEscape::Literal("\\Z"),
        _ => abc::escaping::SpanEscape::Keep,
    })
}

/// Represents data type family.
#[derive(Debug, Clone, Copy, strum::EnumString)]
#[strum(ascii_case_insensitive)]
enum DataTypeKind {
    #[strum(
        serialize = "integer",
        serialize = "int",
        serialize = "smallint",
        serialize = "tinyint",
        serialize = "bigint",
        serialize = "mediumint",
        serialize = "decimal",
        serialize = "float",
        serialize = "double",
        serialize = "bit",
        serialize = "char",
        serialize = "varchar",
        serialize = "tinytext",
        serialize = "text",
        serialize = "mediumtext",
        serialize = "longtext",
        serialize = "binary",
        serialize = "varbinary",
        serialize = "blob",
        serialize = "tinyblob",
        serialize = "mediumblob",
        serialize = "longblob",
        serialize = "enum",
        serialize = "set",
        serialize = "date",
        serialize = "time",
        serialize = "datetime",
        serialize = "timestamp",
        serialize = "year",
        serialize = "json",
        serialize = "vector",
        serialize = "geometry",
        serialize = "point",
        serialize = "polygon",
        serialize = "linestring"
    )]
    Supported,

    /// Correct version is `text`
    #[strum(serialize = "string")]
    String,

    /// Correct version is `tinyint(1)`
    #[strum(serialize = "bool", serialize = "boolean")]
    Boolean,

    /// The closest version is `timestamp` itself
    #[strum(
        serialize = "timestamptz",
        serialize = "timestamp with timezone",
        serialize = "timestamp with time zone"
    )]
    TimestampWithTimezone,

    // There's no way to normalize `timestamp without timezone`
    // or `timestamptz`. MySQL datetime system has differences.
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
        Self::Unsupported
    }
}
