/// Represent a `CREATE SCHEMA` statement.
///
/// ```ignore
/// CREATE SCHEMA [IF NOT EXISTS] <name> [AUTHORIZATION <authorization>]
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CreateSchema {
    /// Schema name e.g. `"datasets"`
    pub name: arcstr::ArcStr,

    /// Emits `IF NOT EXISTS`.
    pub if_not_exists: bool,

    /// Authorization name.
    pub authorization: Option<arcstr::ArcStr>,
}

/// Represents `CASCADE` and `RESTRICT` keywords in `DROP SCHEMA` statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, strum::EnumString, strum::IntoStaticStr)]
#[strum(ascii_case_insensitive)]
pub enum DropSchemaBehavior {
    /// Emits `CASCADE`.
    #[strum(serialize = "CASCADE")]
    Cascade,
    /// Emits `RESTRICT`.
    #[strum(serialize = "RESTRICT")]
    Restrict,
}

/// Represent a `DROP SCHEMA` statement.
///
/// ```ignore
/// DROP SCHEMA [IF EXISTS] <name> [CASCADE | RESTRICT]
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DropSchema {
    /// Schema name e.g. `"datasets"`
    pub name: arcstr::ArcStr,

    /// Emits `IF EXISTS`.
    pub if_exists: bool,

    /// `CASCADE` and `RESTRICT` keywords
    pub behavior: Option<DropSchemaBehavior>,
}
