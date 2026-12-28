//! DuckDB SQL dialect configuration and [`abc::DialectExt`] implementation.

use rapidquery_internal::template;
use rapidquery_internal::write::RqWrite;

use super::abc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct DuckDB;

const CONFIG: abc::Config = abc::Config {
    placeholder: template::Template::new("${}"),
    identifier: template::Template::new("\"{double}\""),
    boolean_format: abc::BooleanFormat::Keyword,
    string: template::Template::new("E'{hex}'"),
    uuid: template::Template::new("UUID '{}'"),
    bytes: template::Template::new(r#"X'{}'"#),
    array: template::Template::new("array_value({})"),
    null_treatment: abc::NullTreatment::InsideParens,
    function_filter: abc::FunctionFilter::OutsideFilter { requires_where: false },
    is_distinct_from: abc::IsDistinctFrom::Standard,
    cast_syntax: abc::CastSyntax::Shorthand,
    trim_syntax: abc::TrimSyntax::Function { supports_characters: true },

    create_schema_features: abc::CreateSchemaFeaturesFlag::all()
        .difference(abc::CreateSchemaFeaturesFlag::AUTHORIZATION),
    drop_schema_features: abc::DropSchemaFeaturesFlag::all(),

    create_index_features: abc::CreateIndexFeatures {
        if_not_exists: true,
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
        rename: abc::AlterIndexRenameSyntax::Unsupported,
        rebuild: abc::AlterIndexRebuildFeatures {
            template: template::Template::empty(),
            online: "",
        },
    },
    drop_index_features: abc::DropIndexFeatures {
        if_exists: true,
        cascade: true,
        restrict: false,
        table: abc::DropIndexTable::NameOnly,
    },

    drop_table_features: abc::DropTableFeatures {
        if_exists: true,
        cascade: Some("CASCADE"),
        restrict: true,
    },

    column_features: abc::ColumnFeatures {
        auto_increment: None,
        features: abc::ColumnFeatureFlags::GENERATED,
    },
    referential_action: false,
    alter_table_features: abc::AlterTableFeatures {
        add_column_keyword: true,
        rename_syntax: abc::AlterTableRenameSyntax::Standard,
        add_constraints: abc::AlterTableConstraintFlags::PRIMARY_KEY
            .union(abc::AlterTableConstraintFlags::UNIQUE),
        drop_constraint: false,
    },
    create_type_features: abc::CreateTypeFeatures {
        alias: template::Template::new("CREATE TYPE {name} AS {type}"),
        r#enum: template::Template::new("CREATE TYPE {name} AS ENUM ({values})"),
        r#struct: template::Template::new("CREATE TYPE {name} AS STRUCT({fields})"),
    },
    drop_type_features: abc::DropTypeFeatures {
        r#type: abc::DropTypeKind::Type,
        r#enum: abc::DropTypeKind::Type,
        r#struct: abc::DropTypeKind::Type,
        cascade: Some("CASCADE"),
        restrict: true,
    },
    drop_sequence: true,
};

impl abc::DialectExt for DuckDB {
    #[inline(always)]
    fn name(&self) -> &'static str {
        "duckdb"
    }

    #[inline(always)]
    fn config(&self) -> &'static abc::Config {
        &CONFIG
    }

    fn supports_data_type(&self, raw: &str) -> abc::DataTypeResult {
        let (kind, is_parameterized) = abc::detect_data_type_kind::<DataTypeKind>(raw);

        match kind {
            DataTypeKind::Supported => abc::DataTypeResult::Supported,
            DataTypeKind::TimestampWithTimezone if !is_parameterized => {
                abc::DataTypeResult::Modified(String::from("TIMESTAMPTZ"))
            }
            DataTypeKind::TimestampWithoutTimezone if !is_parameterized => {
                abc::DataTypeResult::Modified(String::from("TIMESTAMP"))
            }
            _ => abc::DataTypeResult::Unsupported,
        }
    }

    #[inline(always)]
    fn write_bits<W: RqWrite>(&self, writer: &mut W, bits: i64) -> crate::error::Result<()> {
        writer.write_fmt(format_args!("B'{bits:b}'"));
        Ok(())
    }

    /// Write a number as a native bit literal.
    fn write_chrono<W: RqWrite>(
        &self,
        writer: &mut W,
        value: abc::ChronoType,
    ) -> crate::error::Result<()> {
        match value {
            abc::ChronoType::Time(v) => {
                let value = v.format("%H:%M:%S%.f").to_string();
                writer.write_str("TIME ");
                self.write_string_literal(writer, &value);
            }
            abc::ChronoType::Date(v) => {
                let value = v.format("%Y-%m-%d").to_string();
                writer.write_str("DATE ");
                self.write_string_literal(writer, &value);
            }
            abc::ChronoType::NaiveDatetime(v) => {
                let value = v.format("%Y-%m-%d %H:%M:%S%.f").to_string();
                writer.write_str("TIMESTAMP ");
                self.write_string_literal(writer, &value);
            }
            abc::ChronoType::AwareDatetime(v) => {
                let value = v.format("%Y-%m-%d %H:%M:%S%.f%:z").to_string();
                writer.write_str("TIMESTAMPTZ ");
                self.write_string_literal(writer, &value);
            }
        }

        Ok(())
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
            crate::ast::expr::BinaryOperator::BitXor => abc::BinaryOperatorSyntax::Function("XOR"),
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
}

/// Represents data type family.
#[derive(Debug, Clone, Copy, strum::EnumString)]
#[strum(ascii_case_insensitive)]
enum DataTypeKind {
    /// Everything is supported since dialect supports user-defined/custom types
    #[strum(disabled)]
    Supported,

    /// Correct version is `timestamptz`
    #[strum(serialize = "timestamp with timezone", serialize = "timestamp with time zone")]
    TimestampWithTimezone,

    /// Correct version is `timestamp`
    #[strum(serialize = "timestamp without timezone", serialize = "timestamp without time zone")]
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
