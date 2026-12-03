#![allow(unsafe_op_in_unsafe_fn)]
#![allow(stable_features)] // optimize_attribute is stable since 1.102 nightly
#![cfg_attr(feature = "nightly", feature(optimize_attribute))]

// # Architecture
// - `error`: depends on nothing
//  Error types for the crate.
//
// - `ast`: depends on `error`
//  SQL ASTs implementations.
//
// - `dialect`: depends on `ast`, `error`
//  Dialect configurations & implementations. Features & hooks.
//
// - `traits/serialize`: depends on `dialect`, `ast`, `error`
//  `Serialize` trait and implement it on necessary ASTs (such as ValueSerializer).
//
// - `traits/write_sql`: depends on `dialect`, `ast`, `traits/serialize`, `error`
//  defines `WriteSQL` trait and implements it on ASTs.
//
// - `traits/python_repr`: depends on `dialect`, `ast`, `traits/serialize`, `error`
//  defines `PythonRepr` trait and implements it on ASTs.
//
// - `python`: depends on all
//  Bridge ASTs, dialects, and serializers to Python.
//
// ## Typeref
// We keep an interned cache of all required `PyTypeObject`s in `typeref`.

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
