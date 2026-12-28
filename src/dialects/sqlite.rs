//! SQLite SQL dialect configuration and [`abc::DialectExt`] implementation.

use rapidquery_internal::template;

use super::abc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SQLite;

const CONFIG: abc::Config = abc::Config {
    placeholder: template::Template::new("?"),
    identifier: template::Template::new("\"{double}\""),
    boolean_format: abc::BooleanFormat::Integer,
    string: template::Template::new("'{single}'"),
    uuid: template::Template::empty(),
    bytes: template::Template::new("X'{}'"),
    array: template::Template::empty(),
    null_treatment: abc::NullTreatment::Unsupported,
    function_filter: abc::FunctionFilter::OutsideFilter { requires_where: true },
    is_distinct_from: abc::IsDistinctFrom::Standard,
    cast_syntax: abc::CastSyntax::CastFunction,
    trim_syntax: abc::TrimSyntax::Function { supports_characters: true },

    create_schema_features: abc::CreateSchemaFeaturesFlag::empty(),
    drop_schema_features: abc::DropSchemaFeaturesFlag::empty(),

    create_index_features: abc::CreateIndexFeatures {
        if_not_exists: true,
        column_order: true,
        expressions: true,
        partial: true,
        include: false,
        index_type: abc::IndexTypePlacement::Unsupported,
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
        cascade: false,
        restrict: false,
        table: abc::DropIndexTable::NameOnly,
    },

    drop_table_features: abc::DropTableFeatures { if_exists: true, cascade: None, restrict: false },

    column_features: abc::ColumnFeatures {
        auto_increment: Some("AUTOINCREMENT"),
        features: abc::ColumnFeatureFlags::GENERATED,
    },
    referential_action: true,
    alter_table_features: abc::AlterTableFeatures {
        add_column_keyword: true,
        rename_syntax: abc::AlterTableRenameSyntax::Standard,
        add_constraints: abc::AlterTableConstraintFlags::empty(),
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

    #[inline]
    fn create_sequence_features(
        &self,
        _name: &crate::ast::expr::Ident,
        _if_not_exists: bool,
    ) -> crate::error::Result<Option<crate::dialects::abc::CreateSequenceFeatures>> {
        Ok(None)
    }
}
