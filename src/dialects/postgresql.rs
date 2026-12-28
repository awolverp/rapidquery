//! PostgreSQL SQL dialect configuration and [`abc::DialectExt`] implementation.

use rapidquery_internal::template;
use rapidquery_internal::write::RqWrite;

use super::abc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct PostgreSQL;

const CONFIG: abc::Config = abc::Config {
    placeholder: template::Template::new("${}"),
    identifier: template::Template::new("\"{double}\""),
    boolean_format: abc::BooleanFormat::Keyword,
    string: template::Template::new("E'{hex}'"),
    uuid: template::Template::new("'{}'::uuid"),
    bytes: template::Template::new(r#"'\x{}'"#),
    array: template::Template::new("ARRAY[{}]"),
    null_treatment: abc::NullTreatment::Unsupported,
    function_filter: abc::FunctionFilter::OutsideFilter { requires_where: true },
    is_distinct_from: abc::IsDistinctFrom::Standard,
    cast_syntax: abc::CastSyntax::Shorthand,
    trim_syntax: abc::TrimSyntax::SqlFrom,

    create_schema_features: abc::CreateSchemaFeaturesFlag::all(),
    drop_schema_features: abc::DropSchemaFeaturesFlag::all(),

    create_index_features: abc::CreateIndexFeatures {
        if_not_exists: true,
        column_order: true,
        expressions: true,
        partial: true,
        include: true,
        index_type: abc::IndexTypePlacement::BeforeColumns,
    },
    alter_type_features: abc::AlterTypeFeatures {
        rename: abc::AlterTypeRenameSyntax::Template(template::Template::new(
            "ALTER TYPE {name} RENAME TO {to_name}",
        )),
        add_value: true,
        rename_value: true,
    },
    alter_index_features: abc::AlterIndexFeatures {
        rename: abc::AlterIndexRenameSyntax::Template(template::Template::new(
            "ALTER INDEX {name} RENAME TO {to_name}",
        )),
        rebuild: abc::AlterIndexRebuildFeatures {
            template: template::Template::new("REINDEX INDEX{online} {name}"),
            online: " CONCURRENTLY",
        },
    },
    drop_index_features: abc::DropIndexFeatures {
        if_exists: true,
        cascade: true,
        restrict: true,
        table: abc::DropIndexTable::NameOnly,
    },

    drop_table_features: abc::DropTableFeatures {
        if_exists: true,
        cascade: Some("CASCADE"),
        restrict: true,
    },

    column_features: abc::ColumnFeatures {
        auto_increment: Some("GENERATED ALWAYS AS IDENTITY"),
        features: abc::ColumnFeatureFlags::GENERATED,
    },
    referential_action: true,
    alter_table_features: abc::AlterTableFeatures {
        add_column_keyword: true,
        rename_syntax: abc::AlterTableRenameSyntax::Standard,
        add_constraints: abc::AlterTableConstraintFlags::all(),
        drop_constraint: true,
    },
    create_type_features: abc::CreateTypeFeatures {
        alias: template::Template::new("CREATE DOMAIN {name} AS {type}"),
        r#enum: template::Template::new("CREATE TYPE {name} AS ENUM ({values})"),
        r#struct: template::Template::new("CREATE TYPE {name} AS ({fields})"),
    },
    drop_type_features: abc::DropTypeFeatures {
        r#type: abc::DropTypeKind::Domain,
        r#enum: abc::DropTypeKind::Type,
        r#struct: abc::DropTypeKind::Type,
        cascade: Some("CASCADE"),
        restrict: true,
    },
    drop_sequence: true,
};

impl abc::DialectExt for PostgreSQL {
    #[inline(always)]
    fn name(&self) -> &'static str {
        "postgresql"
    }

    #[inline(always)]
    fn config(&self) -> &'static abc::Config {
        &CONFIG
    }

    #[inline(always)]
    fn write_bits<W: RqWrite>(&self, writer: &mut W, bits: i64) -> crate::error::Result<()> {
        writer.write_fmt(format_args!("B'{bits:b}'"));
        Ok(())
    }

    fn supports_data_type(&self, raw: &str) -> abc::DataTypeResult {
        let (kind, is_parameterized) = abc::detect_data_type_kind::<DataTypeKind>(raw);

        match kind {
            DataTypeKind::Supported => abc::DataTypeResult::Supported,
            DataTypeKind::TimeWithTimezone if !is_parameterized => {
                abc::DataTypeResult::Modified(String::from("TIME WITH TIME ZONE"))
            }
            DataTypeKind::TimeWithoutTimezone if !is_parameterized => {
                abc::DataTypeResult::Modified(String::from("TIME WITHOUT TIME ZONE"))
            }
            DataTypeKind::TimestampWithTimezone if !is_parameterized => {
                abc::DataTypeResult::Modified(String::from("TIMESTAMPTZ"))
            }
            DataTypeKind::TimestampWithoutTimezone if !is_parameterized => {
                abc::DataTypeResult::Modified(String::from("TIMESTAMP WITHOUT TIME ZONE"))
            }
            _ => abc::DataTypeResult::Unsupported,
        }
    }

    #[inline]
    fn tuple_tokens<'a>(&'a self, select_columns: bool) -> crate::dialects::abc::TupleTokens<'a> {
        if select_columns {
            abc::TupleTokens { min_length: 0, start: "ROW(", end: ")" }
        } else {
            abc::TupleTokens { min_length: 1, start: "(", end: ")" }
        }
    }

    #[inline]
    fn binary_operator_syntax<'a>(
        &self,
        operator: &'a crate::ast::expr::BinaryOperator,
    ) -> crate::dialects::abc::BinaryOperatorSyntax<'a> {
        match operator {
            crate::ast::expr::BinaryOperator::BitXor => abc::BinaryOperatorSyntax::Infix("#"),
            _ => abc::BinaryOperatorSyntax::Infix(operator.as_ref()),
        }
    }

    #[inline]
    fn like_syntax(
        &self,
        case_insensitive: bool,
        _has_escape: bool,
    ) -> crate::dialects::abc::LikeSyntax {
        if case_insensitive { abc::LikeSyntax::ILike } else { abc::LikeSyntax::Like }
    }

    fn like_any_syntax(&self, has_escape: bool) -> crate::dialects::abc::LikeAnySyntax {
        if has_escape {
            // PostgreSQL does not support `ESCAPE` clause in `LIKE ANY`,
            // so we fallback to `LIKE ... OR LIKE ...`
            abc::LikeAnySyntax::OrExpansion
        } else {
            abc::LikeAnySyntax::ArrayConstructor
        }
    }

    #[inline]
    fn alter_sequence_features(
        &self,
        _name: &crate::ast::expr::Ident,
        _if_exists: bool,
    ) -> crate::error::Result<Option<abc::AlterSequenceFeatures>> {
        Ok(Some(abc::AlterSequenceFeatures {
            keyword_spacing: true,
            restart_with: "RESTART WITH",
            if_exists: abc::AlterSequenceIfExists::Standard,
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

    /// Correct version is `time with time zone`
    #[strum(serialize = "time with timezone")]
    TimeWithTimezone,

    /// Correct version is `time without time zone`
    #[strum(serialize = "time without timezone")]
    TimeWithoutTimezone,

    /// Correct version is `timestamptz`
    #[strum(serialize = "timestamp with timezone", serialize = "timestamp with time zone")]
    TimestampWithTimezone,

    /// Correct version is `timestamp without time zone`
    #[strum(serialize = "timestamp without timezone")]
    TimestampWithoutTimezone,

    #[allow(dead_code)]
    #[strum(disabled)]
    Unsupported,
}

impl abc::DataTypeKindProtocol for DataTypeKind {
    fn array() -> Self {
        Self::Supported
    }

    fn interval() -> Self {
        Self::Supported
    }

    fn unknown() -> Self {
        // Custom types
        Self::Supported
    }
}
