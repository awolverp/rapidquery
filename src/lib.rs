//! RapidQuery: a fast, multi-dialect Python SQL query builder backed by Rust.
//!
//! # Architecture & Layering
//!
//! ```text
//!                      +--------------------+
//!                      |       python       |  PyO3 classes, extractors, module init
//!                      +---------+----------+
//!                                |
//!          +---------------------+---------------------+
//!          v                                           v
//! +--------------------+                     +--------------------+
//! |       traits       |                     |      typeref       |
//! |  serialize         |                     |  interned Python   |
//! |  write_sql         |                     |  type pointers     |
//! |  python_repr       |                     +--------------------+
//! +---------+----------+
//!           |
//!           v
//! +--------------------+
//! |      dialects      |  DialectExt, Config, DuckDB/MsSQL/MySQL/Oracle/PG/SQLite
//! +---------+----------+
//!           |
//!           v
//! +--------------------+
//! |        ast         |  Expr, DDL statements, DataType (plain Rust data types)
//! +---------+----------+
//!           |
//!           v
//! +--------------------+
//! |       error        |  Unified Error, ErrorKind, and Result alias
//! +--------------------+
//! ```
//!
//! # How a Query Travels from Python to SQL
//!
//! 1. **Construction (`python` -> `ast`)**: Python calls constructors on classes
//!    in [`python::expr`] or [`python::ddl`].
//!
//! 2. **Dialect rules (`dialects`)**: Each supported database implements
//!    [`dialects::DialectExt`] and holds a static [`dialects::abc::Config`].
//!
//! 3. **SQL rendering (`traits::write_sql` + `traits::serialize`)**: Calling
//!    `.to_sql(dialect)`/`.build(dialect)` creates writer and invokes [`traits::WriteSQL::write_sql`].
//!
//! 4. **Debugging (`traits::python_repr`)**: Python's `repr()` delegates to
//!    [`traits::PythonRepr::python_repr`], producing constructor-style output.

#![allow(unsafe_op_in_unsafe_fn)]
#![allow(stable_features)] // optimize_attribute is stable since 1.102 nightly
#![cfg_attr(feature = "nightly", feature(optimize_attribute))]

pub mod ast;
pub mod dialects;
pub mod error;
pub mod python;
pub mod traits;
pub mod typeref;

/// Register nested `#[pymodule]` exports in `sys.modules`.
///
/// https://github.com/PyO3/pyo3/issues/759#issuecomment-4041245073
#[cold]
#[inline(never)]
fn register_submodules(
    module: &pyo3::Bound<'_, pyo3::types::PyModule>,
    path: &str,
) -> pyo3::PyResult<()> {
    use pyo3::types::PyAnyMethods;
    use pyo3::types::PyModuleMethods;

    let py = module.py();
    let sys_modules = py.import("sys")?.getattr("modules")?;
    for submod_name in module.index()? {
        let submod_name = submod_name.extract::<String>()?;
        let submod = module.getattr(&submod_name)?;
        let modpath = format!("{path}.{submod_name}");

        if let Ok(submod) = submod.cast::<pyo3::types::PyModule>() {
            submod.setattr("__name__", &modpath)?;
            if let Some((package, _)) = modpath.rsplit_once('.') {
                submod.setattr("__package__", package)?;
            }

            register_submodules(submod, &modpath)?;
            sys_modules.set_item(&modpath, submod)?;
        }
    }

    Ok(())
}

/// RapidQuery: The fast, high-performance, easy-to-use, and multi-dialect query builder
/// written in Rust
#[pyo3::pymodule(gil_used = false)]
mod _core {
    #[pymodule_export]
    use super::python::exceptions_mod;

    #[pymodule_export]
    use super::python::dialects_mod;

    #[pymodule_export]
    use super::python::serializers_mod;

    #[pymodule_export]
    use super::python::expr_mod;

    #[pymodule_export]
    use super::python::ddl_mod;

    #[pymodule_init]
    #[cold]
    fn init(m: &pyo3::Bound<'_, pyo3::types::PyModule>) -> pyo3::PyResult<()> {
        use pyo3::types::PyAnyMethods;
        use pyo3::types::PyModuleMethods;

        crate::typeref::initialize_typeref(m.py());

        m.add(
            "_feature_only_stdlib_json",
            cfg_select! {
                feature = "only-stdlib-json" => true,
                not(feature = "only-stdlib-json") => false,
            },
        )?;
        m.add(
            "_feature_only_orjson",
            cfg_select! {
                feature = "only-orjson" => true,
                not(feature = "only-orjson") => false,
            },
        )?;

        let mod_path = m.name()?.extract::<String>()?;
        super::register_submodules(m, &mod_path)
    }
}
