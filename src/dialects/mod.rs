//! SQL dialect configurations and implementations.

pub mod abc;
pub use abc::DialectExt;

mod duckdb;
pub use duckdb::DuckDB;

mod mssql;
pub use mssql::MsSQL;

mod mysql;
pub use mysql::MySQL;

mod oracle;
pub use oracle::Oracle;

mod postgresql;
pub use postgresql::PostgreSQL;

mod sqlite;
pub use sqlite::SQLite;

#[whichever::dispatch(abc::DialectExt)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dialect {
    DuckDB(DuckDB),
    MsSQL(MsSQL),
    MySQL(MySQL),
    Oracle(Oracle),
    PostgreSQL(PostgreSQL),
    SQLite(SQLite),
}
