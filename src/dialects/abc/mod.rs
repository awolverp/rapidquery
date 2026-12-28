//! Abstract base dialect interface ([`DialectExt`]) and static [`Config`] schema.
//!
//! Guidelines for dialect options:
//! - Prefer fields on [`Config`] when behavior depends only on the dialect.
//! - Add a method on [`DialectExt`] when behavior depends on runtime AST arguments.

use rapidquery_internal::template;

mod data_type;
pub use data_type::DataTypeKindProtocol;
pub use data_type::detect_data_type_kind;

use crate::error;

pub mod escaping;

#[whichever::dispatchable]
pub trait DialectExt {
    /// Dialect name (lowercase)
    #[must_use]
    fn name(&self) -> &'static str;

    /// Dialect configuration
    #[must_use]
    fn config(&self) -> &'static crate::dialects::abc::Config;

    /// Whether dialect supports that kind of data type
    ///
    /// Also dialect may try to normalize these data types:
    /// - `INT`/`INTEGER`
    /// - `FLOAT`
    /// - `DOUBLE`
    /// - `DECIMAL`
    /// - `BIGINT`
    /// - `STRING`
    /// - `TIME`
    /// - `DATE`
    /// - `DATETIME`
    /// - `TIMESTAMP`/`TIMESTAMP WITHOUT TIME ZONE`/`TIMESTAMP WITHOUT TIMEZONE`
    /// - `TIMESTAMPTZ`/`TIMESTAMP WITH TIME ZONE`/`TIMESTAMP WITH TIMEZONE`
    /// - `UUID`
    /// - `BLOB`/`BINARY`
    /// - `BOOL`/`BOOLEAN`
    #[must_use]
    #[inline(always)]
    #[allow(unused_variables)]
    fn supports_data_type(&self, raw: &str) -> crate::dialects::abc::DataTypeResult {
        DataTypeResult::Supported
    }

    /// Escape `ident` and wrap it in this dialect's identifier delimiters.
    #[inline]
    fn write_identifier<W: rapidquery_internal::write::RqWrite>(
        &self,
        writer: &mut W,
        ident: &str,
    ) {
        let config = self.config();
        config.identifier.write_to(
            writer,
            // double:   `"` -> `""`
            // single:   `'` -> `''`
            // bracket:  `]` -> `]]`
            // backtick: `` ` `` -> ``` `` ```
            // slash*:   backslash style, see `write_identifier_backslash_escape`
            |key, out| match key {
                "double" => template::replace_to(ident, '"', "\"\"", out),
                "single" => template::replace_to(ident, '\'', "''", out),
                "bracket" => template::replace_to(ident, ']', "]]", out),
                "backtick" => template::replace_to(ident, '`', "``", out),
                "slashdouble" => {
                    escaping::write_identifier_backslash_escape(out, ident, b'"', "\\\"")
                }
                "slashsingle" => {
                    escaping::write_identifier_backslash_escape(out, ident, b'\'', "\\'")
                }
                "slashbracket" => {
                    escaping::write_identifier_backslash_escape(out, ident, b']', "\\]")
                }
                "slashbacktick" => {
                    escaping::write_identifier_backslash_escape(out, ident, b'`', "\\`")
                }
                _ => unreachable!("invalid key - write_identifier"),
            },
        )
    }

    /// Escape `raw` and wrap it as a complete string literal.
    ///
    /// # Note
    /// Some dialects rejects NUL byte, but it does not worth checking and rejecting it
    /// because of its overhead.
    #[inline]
    fn write_string_literal<W: rapidquery_internal::write::RqWrite>(
        &self,
        writer: &mut W,
        raw: &str,
    ) {
        let config = self.config();

        config.string.write_to(
            writer,
            // single: Escape ' → ''. Other characters are unchanged.
            // double: Escape " → "". Other characters are unchanged.
            // hex: Escape \\, \', \n, \r, \t; other C0/DEL as \xNN.
            // hex_quote: hex plus \".
            // unicode: Other C0/DEL as \uNNNN. No \".
            // unicode_quote: unicode plus \".
            |key, out| match key {
                "single" => template::replace_to(raw, '\'', "''", out),
                "double" => template::replace_to(raw, '"', "\"\"", out),
                "hex" => escaping::write_backslash_hex(out, raw, false),
                "hex_quote" => escaping::write_backslash_hex(out, raw, true),
                "unicode" => escaping::write_backslash_unicode(out, raw, false),
                "unicode_quote" => escaping::write_backslash_unicode(out, raw, true),
                _ => unreachable!("invalid key - write_string_literal"),
            },
        );
    }

    /// Write `bytes` as a native blob/bytea/varbyte literal.
    #[inline]
    fn write_bytes<W: rapidquery_internal::write::RqWrite>(&self, writer: &mut W, bytes: &[u8]) {
        let config = self.config();
        config.bytes.write_to(writer, |_, out| escaping::bytes_to_hex(out, bytes));
    }

    /// Write a number as a native bit literal.
    #[inline]
    #[allow(unused_variables)]
    fn write_bits<W: rapidquery_internal::write::RqWrite>(
        &self,
        writer: &mut W,
        bits: i64,
    ) -> crate::error::Result<()> {
        Err(error::Error::write_sql_error("bit literals are not supported by this dialect"))
    }

    /// Write literal value of different types of datetime/time/date.
    #[inline]
    fn write_chrono<W: rapidquery_internal::write::RqWrite>(
        &self,
        writer: &mut W,
        value: crate::dialects::abc::ChronoType,
    ) -> crate::error::Result<()> {
        match value {
            ChronoType::Time(v) => {
                let value = v.format("%H:%M:%S%.f").to_string();
                self.write_string_literal(writer, &value);
            }
            ChronoType::Date(v) => {
                let value = v.format("%Y-%m-%d").to_string();
                self.write_string_literal(writer, &value);
            }
            ChronoType::NaiveDatetime(v) => {
                let value = v.format("%Y-%m-%d %H:%M:%S%.f").to_string();
                self.write_string_literal(writer, &value);
            }
            ChronoType::AwareDatetime(v) => {
                let value = v.format("%Y-%m-%d %H:%M:%S%.f%:z").to_string();
                self.write_string_literal(writer, &value);
            }
        }

        Ok(())
    }

    /// start/end tokens, and minimum length for tuple expressions in different situations.
    ///
    /// Most of dialects has different syntax for tuple expressions in `SELECT <tuple>` and other
    /// places. a true `select_columns` means we want tuple syntax for `SELECT <tuple>`.
    #[inline]
    fn tuple_tokens(&self, _select_columns: bool) -> crate::dialects::abc::TupleTokens<'_> {
        TupleTokens { min_length: 1, start: "(", end: ")" }
    }

    /// Specifies position/spacing of unary operator, when dialect supports it.
    ///
    /// Dialect may change the operator token.
    #[inline]
    fn unary_operator_syntax<'a>(
        &self,
        operator: &'a crate::ast::expr::UnaryOperator,
    ) -> crate::dialects::abc::UnaryOperatorSyntax<'a> {
        match operator {
            crate::ast::expr::UnaryOperator::Not => {
                UnaryOperatorSyntax::SpacedPrefix(operator.into())
            }
            crate::ast::expr::UnaryOperator::BitNot
            | crate::ast::expr::UnaryOperator::Minus
            | crate::ast::expr::UnaryOperator::Plus => {
                UnaryOperatorSyntax::GluedPrefix(operator.into())
            }
        }
    }

    /// Specifies position/spacing of binary operator, when dialect supports it.
    ///
    /// Dialect may change the operator token.
    #[inline]
    fn binary_operator_syntax<'a>(
        &self,
        operator: &'a crate::ast::expr::BinaryOperator,
    ) -> crate::dialects::abc::BinaryOperatorSyntax<'a> {
        BinaryOperatorSyntax::Infix(operator.as_ref())
    }

    /// How scalar `LIKE` / `ILIKE` is rendered.
    #[inline]
    fn like_syntax(
        &self,
        case_insensitive: bool,
        _has_escape: bool,
    ) -> crate::dialects::abc::LikeSyntax {
        if case_insensitive { LikeSyntax::LikeLower } else { LikeSyntax::Like }
    }

    /// How `LIKE ANY` / `ILIKE ANY` is rendered.
    #[inline]
    fn like_any_syntax(&self, _has_escape: bool) -> crate::dialects::abc::LikeAnySyntax {
        LikeAnySyntax::OrExpansion
    }

    /// How `CREATE TABLE` is rendered.
    #[inline]
    #[allow(unused_variables)]
    fn create_table_features(
        &self,
        name: &crate::ast::expr::Ident,
        if_not_exists: bool,
    ) -> crate::error::Result<crate::dialects::abc::CreateTableFeatures> {
        Ok(CreateTableFeatures {
            temporary: Some("TEMPORARY"),
            comment: false,
            if_not_exists: CreateTableIfNotExists::Standard,
        })
    }

    /// How `CREATE SEQUENCE` is rendered, or `None` if unsupported.
    #[inline]
    #[allow(unused_variables)]
    fn create_sequence_features(
        &self,
        name: &crate::ast::expr::Ident,
        if_not_exists: bool,
    ) -> crate::error::Result<Option<crate::dialects::abc::CreateSequenceFeatures>> {
        let ft = CreateSequenceFeatures {
            keyword_spacing: true,
            if_not_exists: CreateSequenceIfNotExists::Standard,
        };
        Ok(Some(ft))
    }

    /// How `ALTER SEQUENCE` is rendered, or `None` if unsupported.
    #[inline]
    #[allow(unused_variables)]
    fn alter_sequence_features(
        &self,
        name: &crate::ast::expr::Ident,
        if_exists: bool,
    ) -> crate::error::Result<Option<crate::dialects::abc::AlterSequenceFeatures>> {
        Ok(None)
    }
}

/// SQL dialect: quoting, literals, and which syntax is legal.
#[rapidquery_macros::define_options]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Positional parameter template e.g. `'?{}'` or `'?'`.
    ///
    /// `{}` is the 1-based index and may be omitted. `'?'` writes the marker
    /// alone. `'${}'` writes `$1`, `$2`, and so on.
    pub placeholder: template::Template<1>,

    /// Identifier template e.g. `"{double}"`
    ///
    /// The template key picks which character is escaped and how. Pick the key
    /// that matches the delimiter in your template, e.g. `` `{backtick}` `` or `[{bracket}]`.
    ///
    /// Escape by doubling (`x` becomes `xx`; other characters are unchanged):
    /// - `double`: `"` (PostgreSQL, SQLite, Oracle, Snowflake, ...)
    /// - `single`: `'`
    /// - `bracket`: `]` (SQL Server)
    /// - `backtick`: `` ` `` (MySQL, Hive, Spark, Databricks, ...)
    ///
    /// Escape with a backslash (`\` and the delimiter get a backslash; `\n`, `\r`, `\t` are
    /// written as escapes; other control characters as `\xNN`):
    /// - `slashdouble`: `"`
    /// - `slashsingle`: `'`
    /// - `slashbracket`: `]`
    /// - `slashbacktick`: `` ` ``
    ///
    /// Only use a `slash*` key when the target database really reads backslash
    /// escapes inside quoted identifiers.
    pub identifier: template::Template<1>,

    /// How a boolean literal is spelled.
    ///
    /// - Keyword: `TRUE` / `FALSE`
    /// - Integer: `1` / `0`
    #[define(enum { Keyword, Integer })]
    pub boolean_format: BooleanFormat,

    /// String template e.g. `E'{hex}'`
    ///
    /// The template key picks how the text is escaped. A string containing `NUL` is rejected.
    /// Pick a key that escapes the delimiter used in your template: `'{single}'` or `"{double}"`.
    ///
    /// Escape by doubling (other characters are unchanged):
    /// - `single`: `'` → `''` (standard SQL, SQL Server, Oracle, SQLite, ...)
    /// - `double`: `"` → `""`
    ///
    /// Escape with a backslash (`\` is always escaped):
    /// - `hex`: Escape `\\`, `\'`, `\n`, `\r`, `\t`; other C0/DEL as `\xNN`. `"` is unchanged.
    /// - `hex_quote`: `hex` plus `\"`. Use it for `"` delimited strings.
    /// - `unicode`: Like `hex`, but other C0/DEL as `\uNNNN`. `"` is unchanged.
    /// - `unicode_quote`: `unicode` plus `\"`. Use it for `"` delimited strings.
    ///
    /// Only use a backslash key when the target database really reads backslash escapes
    /// inside string literals (e.g. MySQL, Hive, Spark, or PostgreSQL `E'...'`).
    pub string: template::Template<1>,

    /// How a UUID literal is spelled, or [`template::Template::empty()`] if unsupported.
    pub uuid: template::Template<1>,

    /// How a bytes is spelled
    pub bytes: template::Template<1>,

    /// The way dialect accepts array values e.g. `ARRAY[{}]`, or [`template::Template::empty()`] if unsupported.
    pub array: template::Template<1>,

    /// The way dialect supports `{IGNORE|RESPECT} NULLS` expressions in functions.
    ///
    /// - Unsupported: Is not supported.
    /// - InsideParens: e.g. `FIRST_VALUE(x IGNORE NULLS)`.
    /// - Postfix: e.g. `FIRST_VALUE(x) IGNORE NULLS`.
    #[define(enum { Unsupported, InsideParens, Postfix })]
    pub null_treatment: NullTreatment,

    /// Function `FILTER` syntax.
    ///
    /// - Unsupported: Is not supported.
    /// - OutsideFilter: e.g. `FIRST_VALUE(x) FILTER ([WHERE ]id > 10)`.
    /// - InsideWhere: e.g. `FIRST_VALUE(x WHERE id > 10)`.
    #[define(enum { Unsupported, OutsideFilter { requires_where: bool }, InsideWhere })]
    pub function_filter: FunctionFilter,

    /// How `IS [NOT] DISTINCT FROM` is spelled.
    ///
    /// - Unsupported: Is not supported.
    /// - Standard: `left IS [NOT] DISTINCT FROM right`.
    /// - NullSafeEqual: `<=>` is null-safe equal (`IS NOT DISTINCT FROM`). `IS DISTINCT FROM` is `NOT (left <=> right)`.
    #[define(enum { Unsupported, Standard, NullSafeEqual })]
    pub is_distinct_from: IsDistinctFrom,

    /// How `CAST` is spelled.
    ///
    /// - CastFunction: `CAST(<expr> AS <data_type>)`.
    /// - Shorthand: `<expr>::<data_type>`.
    #[define(enum { CastFunction, Shorthand })]
    pub cast_syntax: CastSyntax,

    /// How `TRIM` is spelled.
    ///
    /// - SqlFrom: `TRIM([LEADING|TRAILING] [chars FROM] expr)`.
    /// - Function: `TRIM` / `LTRIM` / `RTRIM` `(expr[, chars])`.
    #[define(enum { SqlFrom, Function { supports_characters: bool } })]
    pub trim_syntax: TrimSyntax,

    /// How `CREATE SCHEMA` is rendered
    #[define(bits { SUPPORTED, AUTHORIZATION, IF_NOT_EXISTS })]
    pub create_schema_features: CreateSchemaFeaturesFlag,

    /// Is `DROP SCHEMA` supported? which features are supported?
    #[define(bits { SUPPORTED, IF_EXISTS, BEHAVIOR })]
    pub drop_schema_features: DropSchemaFeaturesFlag,

    /// Features supported for `CREATE INDEX`.
    pub create_index_features: CreateIndexFeatures,

    /// Features supported for `ALTER TYPE`.
    pub alter_type_features: AlterTypeFeatures,

    /// Features supported for `ALTER INDEX`.
    pub alter_index_features: AlterIndexFeatures,

    /// Features supported for `DROP INDEX`.
    pub drop_index_features: DropIndexFeatures,

    /// Features supported for `DROP TABLE`.
    pub drop_table_features: DropTableFeatures,

    /// Column capabilities.
    pub column_features: ColumnFeatures,

    /// Whether `ON DELETE` / `ON UPDATE` referential actions are supported.
    pub referential_action: bool,

    /// Features supported for `ALTER TABLE`.
    pub alter_table_features: AlterTableFeatures,

    /// Features supported for `CREATE TYPE`.
    pub create_type_features: CreateTypeFeatures,

    /// Features supported for `DROP TYPE`.
    pub drop_type_features: DropTypeFeatures,

    /// Whether `DROP SEQUENCE [IF EXISTS]` is supported.
    pub drop_sequence: bool,
}

/// See [`DialectExt::supports_data_type`] for details
#[derive(Debug)]
pub enum DataTypeResult {
    Supported,
    Modified(String),
    Unsupported,
}

/// See [`DialectExt::write_chrono`] for details
#[derive(Debug)]
pub enum ChronoType {
    Time(chrono::NaiveTime),
    Date(chrono::NaiveDate),
    NaiveDatetime(chrono::NaiveDateTime),
    AwareDatetime(chrono::DateTime<chrono::FixedOffset>),
}

/// See [`DialectExt::tuple_tokens`] for details
#[derive(Debug)]
pub struct TupleTokens<'a> {
    pub min_length: u8,
    pub start: &'a str,
    pub end: &'a str,
}

/// See [`DialectExt::unary_operator_syntax`] for details
#[derive(Debug)]
pub enum UnaryOperatorSyntax<'a> {
    Unsupported,
    /// e.g. `<0> <expr>`
    SpacedPrefix(&'a str),
    /// e.g. `<0><expr>`
    GluedPrefix(&'a str),
    /// e.g. `<0>(<expr>)`
    Function(&'a str),
}

/// See [`DialectExt::binary_operator_syntax`] for details
#[derive(Debug)]
pub enum BinaryOperatorSyntax<'a> {
    Unsupported,
    /// e.g. `<left> <0> <right>`
    Infix(&'a str),
    /// e.g. `<0>(<left>, <right>)`
    Function(&'a str),
}

/// See [`DialectExt::like_syntax`] for details
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LikeSyntax {
    /// `x [NOT] LIKE p [ESCAPE c]`
    Like,
    /// `x [NOT] ILIKE p [ESCAPE c]`
    ILike,
    /// `LOWER(x) [NOT] LIKE LOWER(p) [ESCAPE c]`
    LikeLower,
}

/// See [`DialectExt::like_any_syntax`] for details
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LikeAnySyntax {
    /// `(x LIKE p1 OR x LIKE p2)` — delegates each arm to `like_syntax`
    OrExpansion,
    /// `[NOT] (x LIKE ANY (ARRAY[p1, p2]) [ESCAPE c])`
    ArrayConstructor,
    /// `[NOT] (x LIKE ANY (p1, p2) [ESCAPE c])`
    PatternList,
}

/// How `CREATE TABLE` is rendered
#[rapidquery_macros::define_options]
#[derive(Debug)]
pub struct CreateTableFeatures {
    /// The right `TEMPORARY` keyword for the dialect
    ///
    /// `None` means not supported
    pub temporary: Option<&'static str>,

    /// Does dialect support `COMMENT <comment>` clause?
    pub comment: bool,

    /// How we should support `IF NOT EXISTS` clause?
    #[define(enum { Standard, WrapBy(String, String) })]
    pub if_not_exists: CreateTableIfNotExists,
}

#[rapidquery_macros::define_options]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColumnFeatures {
    /// Syntax for auto-increment / identity columns, or `None` if unsupported.
    pub auto_increment: Option<&'static str>,

    /// Column feature flags.
    #[define(bits { GENERATED, COMMENT })]
    pub features: ColumnFeatureFlags,
}

/// How `CREATE INDEX` is rendered
#[rapidquery_macros::define_options]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateIndexFeatures {
    /// Whether `IF NOT EXISTS` is supported
    pub if_not_exists: bool,

    /// Whether column order is supported
    pub column_order: bool,

    /// Whether expressions are supported as INDEX columns
    pub expressions: bool,

    /// Whether partial indexes are supported
    pub partial: bool,

    /// Whether `INCLUDE ...` clause is supported
    pub include: bool,

    /// Specifies the position of index types when supported
    #[define(enum { Unsupported, BeforeColumns, AfterColumns })]
    pub index_type: IndexTypePlacement,
}

/// How `DROP INDEX` is rendered
#[rapidquery_macros::define_options]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropIndexFeatures {
    /// Whether `IF EXISTS` is supported
    pub if_exists: bool,

    /// Whether `CASCADE` clause is supported
    pub cascade: bool,

    /// Whether `RESTRICT` clause is supported
    pub restrict: bool,

    #[define(enum { NameOnly, On, Qualified })]
    pub table: DropIndexTable,
}

/// How `DROP TABLE` is rendered.
#[rapidquery_macros::define_options]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropTableFeatures {
    /// Whether `IF EXISTS` is supported.
    pub if_exists: bool,

    /// SQL clause emitted for `CASCADE`, or `None` if unsupported.
    ///
    /// Some dialects use a different spelling, such as
    /// `CASCADE CONSTRAINTS`.
    pub cascade: Option<&'static str>,

    /// Whether `RESTRICT` is supported.
    pub restrict: bool,
}

/// Features supported for `ALTER TYPE`.
#[rapidquery_macros::define_options]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlterTypeFeatures {
    /// Syntax for renaming a user-defined type.
    ///
    /// - Template: Template-based SQL rename (`{name}`, `{to_name}`).
    /// - MsSqlSpRename: SQL Server `sp_rename` for user-defined data types.
    #[define(enum { Unsupported, Template(template::Template<2>), MsSqlSpRename })]
    pub rename: AlterTypeRenameSyntax,

    /// Whether adding enum values is supported.
    pub add_value: bool,

    /// Whether renaming enum values is supported.
    pub rename_value: bool,
}

/// How `ALTER TABLE` is rendered.
#[rapidquery_macros::define_options]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlterTableFeatures {
    /// Whether `ADD COLUMN` includes the `COLUMN` keyword (`true`) or uses `ADD <col>` (`false`).
    pub add_column_keyword: bool,

    /// How `RENAME TO` and `RENAME COLUMN` are spelled.
    ///
    /// - `Standard`: `ALTER TABLE <t> RENAME TO <new>` / `RENAME COLUMN <old> TO <new>`.
    /// - `MsSqlSpRename`: `EXEC sp_rename ...`.
    #[define(enum { Standard, MsSqlSpRename })]
    pub rename_syntax: AlterTableRenameSyntax,

    /// Which table constraints can be added via `ALTER TABLE ... ADD`.
    #[define(bits { UNIQUE, PRIMARY_KEY, FOREIGN_KEY, CHECK })]
    pub add_constraints: AlterTableConstraintFlags,

    /// Whether `ALTER TABLE ... DROP CONSTRAINT <name>` is supported.
    pub drop_constraint: bool,
}

/// How `CREATE TYPE` is rendered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateTypeFeatures {
    /// Template for scalar/collection type aliases (`CreateTypeDataType::Type`), or [`template::Template::empty()`] if unsupported.
    ///
    /// Keys:
    /// - `{name}`: type identifier
    /// - `{type}`: underlying data type
    pub alias: template::Template<2>,

    /// Template for enumerations (`CreateTypeDataType::Enum`), or [`template::Template::empty()`] if unsupported.
    ///
    /// Keys:
    /// - `{name}`: type identifier
    /// - `{values}`: comma-separated string literals
    /// - `{max_len}`: maximum UTF-8 byte length among values (minimum `1`)
    pub r#enum: template::Template<3>,

    /// Template for composite/struct types (`CreateTypeDataType::Struct`), or [`template::Template::empty()`] if unsupported.
    ///
    /// Keys:
    /// - `{name}`: type identifier
    /// - `{fields}`: comma-separated `<field_name> <field_type>` definitions
    pub r#struct: template::Template<2>,
}

/// How `DROP TYPE` / `DROP DOMAIN` is rendered.
#[rapidquery_macros::define_options]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropTypeFeatures {
    /// Keyword emitted for `TYPE`.
    #[define(enum { Unsupported, Domain, Type })]
    pub r#type: DropTypeKind,
    /// Keyword emitted for `ENUM`.
    pub r#enum: DropTypeKind,
    /// Keyword emitted for `STRUCT`.
    pub r#struct: DropTypeKind,
    /// Clause emitted for `DropBehavior::Cascade` (e.g. `"CASCADE"` or `"FORCE"`), or `None` if unsupported.
    pub cascade: Option<&'static str>,
    /// Whether `DropBehavior::Restrict` (`"RESTRICT"`) is supported.
    pub restrict: bool,
}

/// How `CREATE SEQUENCE` is rendered.
#[rapidquery_macros::define_options]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateSequenceFeatures {
    /// Whether there is a space between `NO` and the keyword (e.g. `NO CYCLE` vs `NOCYCLE`).
    pub keyword_spacing: bool,

    /// How `IF NOT EXISTS` is rendered.
    #[define(enum { Standard, WrapBy(String, String) })]
    pub if_not_exists: CreateSequenceIfNotExists,
}

/// How `ALTER INDEX ... REBUILD` is rendered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlterIndexRebuildFeatures {
    /// Template (`{name}`, `{table}`, `{online}`), or [`template::Template::empty()`] if unsupported.
    pub template: template::Template<3>,
    /// Fragment emitted for `{online}` when `online` is `true` (empty otherwise).
    pub online: &'static str,
}

/// Features supported for `ALTER INDEX`.
#[rapidquery_macros::define_options]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlterIndexFeatures {
    /// Syntax for renaming an index.
    ///
    /// - Template: Template-based SQL rename (`{name}`, `{to_name}`, `{table}`).
    /// - MsSqlSpRename: MsSQL `EXEC sp_rename N'<table>.<name>', N'<to_name>', 'INDEX'`.
    #[define(enum { Unsupported, Template(template::Template<3>), MsSqlSpRename })]
    pub rename: AlterIndexRenameSyntax,
    /// Rebuild/defragment syntax and online option.
    pub rebuild: AlterIndexRebuildFeatures,
}

/// How `ALTER SEQUENCE` is rendered.
#[rapidquery_macros::define_options]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlterSequenceFeatures {
    /// Whether there is a space between `NO` and the keyword (e.g. `NO CYCLE` vs `NOCYCLE`).
    pub keyword_spacing: bool,

    /// Keyword prefix emitted for `start_with` (e.g. `"RESTART WITH"` or `"RESTART START WITH"`).
    pub restart_with: &'static str,

    /// How `IF EXISTS` is rendered.
    #[define(enum { Standard, WrapBy(String, String) })]
    pub if_exists: AlterSequenceIfExists,
}
