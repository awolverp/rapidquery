//! Oracle SQL dialect configuration and [`abc::DialectExt`] implementation.

use rapidquery_internal::template;
use rapidquery_internal::write::RqWrite;

use super::abc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Oracle;

const CONFIG: abc::Config = abc::Config {
    placeholder: template::Template::new(":{}"),
    identifier: template::Template::new("\"{double}\""),
    boolean_format: abc::BooleanFormat::Integer,
    string: template::Template::new("'{single}'"),
    uuid: template::Template::empty(),
    bytes: template::Template::new("HEXTORAW('{}')"),
    array: template::Template::empty(),
    null_treatment: abc::NullTreatment::Postfix,
    function_filter: abc::FunctionFilter::OutsideFilter { requires_where: true },
    is_distinct_from: abc::IsDistinctFrom::Unsupported,
    cast_syntax: abc::CastSyntax::CastFunction,
    trim_syntax: abc::TrimSyntax::SqlFrom,

    create_schema_features: abc::CreateSchemaFeaturesFlag::empty(),
    drop_schema_features: abc::DropSchemaFeaturesFlag::empty(),

    create_index_features: abc::CreateIndexFeatures {
        if_not_exists: false,
        column_order: true,
        expressions: true,
        partial: false,
        include: false,
        index_type: abc::IndexTypePlacement::Unsupported,
    },
    alter_type_features: abc::AlterTypeFeatures {
        rename: abc::AlterTypeRenameSyntax::Unsupported,
        add_value: false,
        rename_value: false,
    },
    alter_index_features: abc::AlterIndexFeatures {
        rename: abc::AlterIndexRenameSyntax::Template(template::Template::new(
            "ALTER INDEX {name} RENAME TO {to_name}",
        )),
        rebuild: abc::AlterIndexRebuildFeatures {
            template: template::Template::new("ALTER INDEX {name} REBUILD{online}"),
            online: " ONLINE",
        },
    },
    drop_index_features: abc::DropIndexFeatures {
        if_exists: true,
        cascade: false,
        restrict: false,
        table: abc::DropIndexTable::NameOnly,
    },

    drop_table_features: abc::DropTableFeatures {
        if_exists: true,
        cascade: Some("CASCADE CONSTRAINTS"),
        restrict: false,
    },

    column_features: abc::ColumnFeatures {
        auto_increment: Some("GENERATED ALWAYS AS IDENTITY"),
        features: abc::ColumnFeatureFlags::GENERATED,
    },
    referential_action: true,
    alter_table_features: abc::AlterTableFeatures {
        add_column_keyword: false,
        rename_syntax: abc::AlterTableRenameSyntax::Standard,
        add_constraints: abc::AlterTableConstraintFlags::all(),
        drop_constraint: true,
    },
    create_type_features: abc::CreateTypeFeatures {
        // FIXME(awolverp): Oracle collections should use `CREATE TYPE <name> AS TABLE OF <elem>`
        // instead of `CREATE DOMAIN ... AS ...` for array data types.
        alias: template::Template::new("CREATE DOMAIN {name} AS {type}"),
        r#enum: template::Template::new(
            "CREATE DOMAIN {name} AS VARCHAR2({max_len}) CHECK (VALUE IN ({values}))",
        ),
        r#struct: template::Template::new("CREATE TYPE {name} AS OBJECT ({fields})"),
    },
    drop_type_features: abc::DropTypeFeatures {
        r#type: abc::DropTypeKind::Domain,
        r#enum: abc::DropTypeKind::Domain,
        r#struct: abc::DropTypeKind::Type,
        cascade: Some("FORCE"),
        restrict: false,
    },
    drop_sequence: true,
};

impl abc::DialectExt for Oracle {
    #[inline(always)]
    fn name(&self) -> &'static str {
        "oracle"
    }

    #[inline(always)]
    fn config(&self) -> &'static abc::Config {
        &CONFIG
    }

    #[inline]
    fn write_chrono<W: RqWrite>(
        &self,
        writer: &mut W,
        value: abc::ChronoType,
    ) -> crate::error::Result<()> {
        match value {
            abc::ChronoType::Time(_) => Err(crate::error::Error::write_sql_error(
                "time literals are not supported by this dialect, use timestamp instead",
            )),
            abc::ChronoType::Date(v) => {
                let value = v.format("%Y-%m-%d").to_string();
                self.write_string_literal(writer, &value);
                Ok(())
            }
            abc::ChronoType::NaiveDatetime(v) => {
                let value = v.format("%Y-%m-%d %H:%M:%S%.f").to_string();
                self.write_string_literal(writer, &value);
                Ok(())
            }
            abc::ChronoType::AwareDatetime(v) => {
                let value = v.format("%Y-%m-%d %H:%M:%S%.f%:z").to_string();
                self.write_string_literal(writer, &value);
                Ok(())
            }
        }
    }

    fn supports_data_type(&self, raw: &str) -> abc::DataTypeResult {
        let (kind, is_parameterized) = abc::detect_data_type_kind::<DataTypeKind>(raw);

        match kind {
            DataTypeKind::Supported => abc::DataTypeResult::Supported,
            DataTypeKind::Double if !is_parameterized => {
                abc::DataTypeResult::Modified(String::from("DOUBLE PRECISION"))
            }
            DataTypeKind::BigInt => abc::DataTypeResult::Modified(String::from("NUMBER(64, 0)")),
            DataTypeKind::String => {
                if is_parameterized {
                    abc::DataTypeResult::Modified(
                        raw.to_ascii_uppercase().replacen("STRING", "VARCHAR2", 1),
                    )
                } else {
                    abc::DataTypeResult::Modified(String::from("VARCHAR2(4000)"))
                }
            }
            DataTypeKind::TimestampTz => {
                abc::DataTypeResult::Modified(String::from("TIMESTAMP WITH TIME ZONE"))
            }
            DataTypeKind::TimestampWithoutTimezone => {
                abc::DataTypeResult::Modified(String::from("TIMESTAMP"))
            }
            DataTypeKind::Binary => abc::DataTypeResult::Modified(String::from("BLOB")),
            _ => abc::DataTypeResult::Unsupported,
        }
    }

    #[inline]
    fn unary_operator_syntax<'a>(
        &self,
        operator: &'a crate::ast::expr::UnaryOperator,
    ) -> crate::dialects::abc::UnaryOperatorSyntax<'a> {
        match operator {
            crate::ast::expr::UnaryOperator::Not => {
                abc::UnaryOperatorSyntax::SpacedPrefix(operator.into())
            }
            crate::ast::expr::UnaryOperator::Minus | crate::ast::expr::UnaryOperator::Plus => {
                abc::UnaryOperatorSyntax::GluedPrefix(operator.into())
            }
            crate::ast::expr::UnaryOperator::BitNot => abc::UnaryOperatorSyntax::Unsupported,
        }
    }

    #[inline]
    fn binary_operator_syntax<'a>(
        &self,
        operator: &'a crate::ast::expr::BinaryOperator,
    ) -> crate::dialects::abc::BinaryOperatorSyntax<'a> {
        match operator {
            crate::ast::expr::BinaryOperator::BitOr => abc::BinaryOperatorSyntax::Unsupported,
            crate::ast::expr::BinaryOperator::BitAnd => {
                abc::BinaryOperatorSyntax::Function("BITAND")
            }
            crate::ast::expr::BinaryOperator::StringConcat => {
                abc::BinaryOperatorSyntax::Function("CONCAT")
            }
            crate::ast::expr::BinaryOperator::Mod => abc::BinaryOperatorSyntax::Function("MOD"),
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
            temporary: Some("PRIVATE TEMPORARY"),
            comment: false,
            if_not_exists: abc::CreateTableIfNotExists::Standard,
        })
    }

    #[inline]
    fn create_sequence_features(
        &self,
        _name: &crate::ast::expr::Ident,
        _if_not_exists: bool,
    ) -> crate::error::Result<Option<abc::CreateSequenceFeatures>> {
        // Unlike other dialects, `keyword_spacing` is false
        Ok(Some(abc::CreateSequenceFeatures {
            keyword_spacing: false,
            if_not_exists: abc::CreateSequenceIfNotExists::Standard,
        }))
    }

    #[inline]
    fn alter_sequence_features(
        &self,
        _name: &crate::ast::expr::Ident,
        _if_exists: bool,
    ) -> crate::error::Result<Option<abc::AlterSequenceFeatures>> {
        Ok(Some(abc::AlterSequenceFeatures {
            keyword_spacing: false,
            restart_with: "RESTART START WITH",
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

    /// Correct version is `double precision`
    #[strum(serialize = "double")]
    Double,

    /// Correct version is `number(64, 0)`
    #[strum(serialize = "bigint")]
    BigInt,

    /// Correct version is `varchar2(x CHAR)`
    #[strum(serialize = "string")]
    String,

    /// Correct version is `timestamp with time zone`
    #[strum(serialize = "timestamptz", serialize = "timestamp with timezone")]
    TimestampTz,

    /// Correct version is `timestamp`
    #[strum(serialize = "timestamp without timezone", serialize = "timestamp without time zone")]
    TimestampWithoutTimezone,

    /// Correct version is `blob`
    #[strum(serialize = "binary")]
    Binary,

    #[strum(serialize = "time")]
    Unsupported,
}

impl abc::DataTypeKindProtocol for DataTypeKind {
    fn array() -> Self {
        Self::Unsupported
    }

    fn interval() -> Self {
        Self::Supported
    }

    fn unknown() -> Self {
        // Custom types
        Self::Supported
    }
}
