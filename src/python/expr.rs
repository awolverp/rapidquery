use pyo3::IntoPyObject;
use rapidquery_internal::pyutils;

use crate::ast::expr;
use crate::error;

use super::from_pyobject;

rapidquery_macros::pyclass_dispatch! {
    #[derive(Debug)]
    "rapidquery.expr.Expr" PyExpr(expr::Expr),

    #[derive(Debug)]
    "rapidquery.expr.Ident" PyIdent => expr::ExprData::Ident(deref expr::Ident),
    #[derive(Debug)]
    "rapidquery.expr.Value" PyValue => expr::ExprData::Value(deref expr::Value),
    #[derive(Debug)]
    "rapidquery.expr.Tuple" PyTuple => expr::ExprData::Tuple(deref expr::Tuple),
    #[derive(Debug)]
    "rapidquery.expr.Unary" PyUnary => expr::ExprData::Unary(deref expr::Unary),
    #[derive(Debug)]
    "rapidquery.expr.Binary" PyBinary => expr::ExprData::Binary(deref expr::Binary),
    #[derive(Debug)]
    "rapidquery.expr.Function" PyFunction => expr::ExprData::Function(deref expr::Function),
    #[derive(Debug)]
    "rapidquery.expr.IsEqual" PyIsEqual => expr::ExprData::IsEqual(deref expr::IsEqual),
    #[derive(Debug)]
    "rapidquery.expr.IsDistinctFrom" PyIsDistinctFrom => expr::ExprData::IsDistinctFrom(deref expr::IsDistinctFrom),
    #[derive(Debug)]
    "rapidquery.expr.IsIn" PyIsIn => expr::ExprData::IsIn(deref expr::IsIn),
    #[derive(Debug)]
    "rapidquery.expr.Cast" PyCast => expr::ExprData::Cast(deref expr::Cast),
    #[derive(Debug)]
    "rapidquery.expr.Between" PyBetween => expr::ExprData::Between(deref expr::Between),
    #[derive(Debug)]
    "rapidquery.expr.Trim" PyTrim => expr::ExprData::Trim(deref expr::Trim),
    #[derive(Debug)]
    "rapidquery.expr.Case" PyCase => expr::ExprData::Case(deref expr::Case),
    #[derive(Debug)]
    "rapidquery.expr.Like" PyLike => expr::ExprData::Like(deref expr::Like),
    #[derive(Debug)]
    "rapidquery.expr.Custom" PyCustom => expr::ExprData::Custom(deref expr::Custom),
}

/// Identifier body written with no quote characters.
#[rapidquery_macros::pyclass("rapidquery.expr.Unquote", eq, hash)]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PyUnquote(pub arcstr::ArcStr);

/// SQL wildcard `*`, used as the last part of an identifier.
#[rapidquery_macros::pyclass("rapidquery.expr.Asterisk", eq, hash)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PyAsterisk;

/// Convert a native part into the matching Python object (`str`, `Unquote`,
/// or `Asterisk`).
#[inline]
fn ident_part_to_pyobject<'py>(
    py: pyo3::Python<'py>,
    ident_part: &expr::IdentPart,
) -> pyo3::PyResult<pyutils::BoundObject<'py>> {
    match ident_part {
        expr::IdentPart::Quote(s) => Ok(pyo3::types::PyString::new(py, s.as_str()).into_any()),
        expr::IdentPart::Unquote(s) => {
            Ok(pyo3::Bound::new(py, PyUnquote(arcstr::ArcStr::from(s.as_str())))?.into_any())
        }
        expr::IdentPart::Asterisk => Ok(pyo3::Bound::new(py, PyAsterisk)?.into_any()),
    }
}

#[pyo3::pymethods]
impl PyIdent {
    #[new]
    #[pyo3(signature = (*parts))]
    fn __new__(parts: pyutils::ArgsType) -> Result<pyo3::PyClassInitializer<Self>, error::Error> {
        use pyo3::types::PyTupleMethods;

        let ident = match parts.len() {
            0 => return Err(error::Error::Ident(error::IdentParseError::Empty)),
            1 => match from_pyobject::extract_ident_argument(parts.get_item(0)?.as_borrowed())? {
                from_pyobject::ExtractedIdentArgument::Ident(ident) => ident,
                from_pyobject::ExtractedIdentArgument::Part(part) => expr::Ident::from(part),
            },
            _ => {
                let mut acc = smallvec::SmallVec::<[expr::IdentPart; 2]>::new();
                for item in parts.iter() {
                    match from_pyobject::extract_ident_argument(item.as_borrowed())? {
                        from_pyobject::ExtractedIdentArgument::Ident(ident) => {
                            acc.extend(ident.into_parts())
                        }
                        from_pyobject::ExtractedIdentArgument::Part(part) => acc.push(part),
                    }
                }

                expr::Ident::from_parts(acc)?
            }
        };

        let parent = expr::Expr::new(ident);
        Ok(pyo3::PyClassInitializer::from(PyExpr::from(parent)).add_subclass(PyIdent))
    }

    fn __len__(slf: pyo3::PyRef<'_, Self>) -> usize {
        Self::to_inner(&slf).len()
    }

    fn __getitem__<'py>(
        slf: pyo3::PyRef<'py, Self>,
        index: isize,
    ) -> pyo3::PyResult<pyutils::BoundObject<'py>> {
        let inner = Self::to_inner(&slf);

        let x = if index < 0 { (inner.len() as isize) + index } else { index };

        match inner.parts().get(x as usize) {
            Some(part) => ident_part_to_pyobject(slf.py(), part),
            None => Err(pyo3::exceptions::PyIndexError::new_err(format!(
                "identifier index {index} is out of range (length {})",
                inner.len()
            ))),
        }
    }

    /// Copy the parts into a list.
    fn to_list<'py>(slf: pyo3::PyRef<'py, Self>) -> pyo3::PyResult<pyutils::BoundObject<'py>> {
        let inner = Self::to_inner(&slf);

        unsafe {
            pyutils::iterator_to_list(
                slf.py(),
                inner.len() as isize,
                inner
                    .parts()
                    .iter()
                    .map(|part| ident_part_to_pyobject(slf.py(), part).map(pyo3::Bound::into_ptr)),
            )
        }
    }
}

#[pyo3::pymethods]
impl PyUnquote {
    #[new]
    #[pyo3(signature = (name, /))]
    fn __new__(name: &str) -> Result<Self, error::Error> {
        // validate the `name`
        expr::IdentPart::unquoted(name)?;

        Ok(Self(arcstr::ArcStr::from(name)))
    }

    /// The identifier body.
    #[getter]
    fn get_name(&self) -> &str {
        self.0.as_str()
    }

    fn __repr__(&self) -> String {
        format!("Unquote({:?})", self.0.as_str())
    }
}

#[pyo3::pymethods]
impl PyAsterisk {
    #[new]
    fn __new__() -> Self {
        Self
    }

    fn __repr__(&self) -> &'static str {
        "Asterisk()"
    }
}

#[pyo3::pymethods]
impl PyValue {
    /// Wrap `object`. Omit `serializer` to infer one from its type.
    #[new]
    #[pyo3(signature = (object, serializer = None, /))]
    fn __new__(
        object: pyutils::BoundObject,
        serializer: Option<pyo3::Bound<'_, super::serializers::PySerializer>>,
    ) -> Result<pyo3::PyClassInitializer<Self>, error::Error> {
        // handle Value(Value(...), new_serializer)
        if unsafe { crate::typeref::check_exact(object.as_ptr(), crate::typeref::VALUE_TYPE) } {
            let expr = unsafe { object.cast_unchecked::<super::expr::PyExpr>() };
            let expr_inner = expr.get().0.clone();

            debug_assert!(
                matches!(&*expr_inner, expr::ExprData::Value(..)),
                "PyValue instance always holds ExprData::Value"
            );

            let inner = match expr::Expr::unwrap_or_clone(expr_inner) {
                expr::ExprData::Value(v) => v,
                _ => unsafe { std::hint::unreachable_unchecked() },
            };

            let value = match serializer {
                Some(x) => expr::Value { object: inner.object, ser: x.get().as_ref().clone() },
                None => inner,
            };

            let parent = PyExpr(expr::Expr::new(value));
            return Ok(pyo3::PyClassInitializer::from(parent).add_subclass(PyValue));
        }

        let value = match serializer {
            Some(x) => expr::Value { object: object.unbind(), ser: x.get().as_ref().clone() },
            None => {
                let ser = from_pyobject::infer_value_serializer(&object)?;
                expr::Value { object: object.unbind(), ser }
            }
        };

        let parent = PyExpr(expr::Expr::new(value));
        Ok(pyo3::PyClassInitializer::from(parent).add_subclass(PyValue))
    }

    /// The wrapped Python object.
    fn get_object(slf: pyo3::PyRef<'_, Self>) -> pyutils::PyObject {
        Self::to_inner(&slf).object.clone_ref(slf.py())
    }

    /// Serializer used by `to_sql`.
    fn get_serializer(slf: pyo3::PyRef<'_, Self>) -> expr::ValueSerializer {
        let inner = Self::to_inner(&slf);
        inner.ser.clone()
    }
}

#[pyo3::pymethods]
impl PyTuple {
    #[new]
    #[pyo3(signature = (*items))]
    fn __new__(
        items: pyutils::ArgsType<'_>,
    ) -> Result<pyo3::PyClassInitializer<Self>, error::Error> {
        use pyo3::types::PyAnyMethods;
        use pyo3::types::PyTupleMethods;

        let mut exprs = Vec::with_capacity(items.len());
        for item in items.iter() {
            exprs.push(item.extract::<from_pyobject::IntoExpr>()?.0);
        }

        let parent = expr::Expr::new(expr::Tuple(exprs));
        Ok(pyo3::PyClassInitializer::from(PyExpr(parent)).add_subclass(Self))
    }

    fn get_items(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<pyo3::Bound<'_, pyo3::PyAny>> {
        use pyo3::IntoPyObject;

        let py = slf.py();
        let items = &Self::to_inner(&slf).0;

        unsafe {
            pyutils::iterator_to_tuple(
                py,
                items.len() as isize,
                items.iter().map(|x| x.clone().into_pyobject(py).map(|x| x.into_ptr())),
            )
        }
    }
}

#[pyo3::pymethods]
impl PyUnary {
    #[new]
    #[pyo3(signature = (operator, expr, /))]
    fn __new__(
        operator: from_pyobject::IntoFromStr<expr::UnaryOperator>,
        expr: from_pyobject::IntoExpr,
    ) -> Result<pyo3::PyClassInitializer<Self>, error::Error> {
        let val = expr::Unary { operator: operator.0, expr: expr.0 };
        Ok(pyo3::PyClassInitializer::from(PyExpr(expr::Expr::new(val))).add_subclass(Self))
    }

    fn get_operator(slf: pyo3::PyRef<'_, Self>) -> &'static str {
        Self::to_inner(&slf).operator.into()
    }

    fn get_expr(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        Self::to_inner(&slf).expr.clone()
    }
}

#[pyo3::pymethods]
impl PyBinary {
    #[new]
    #[pyo3(signature = (left, operator, right, /))]
    fn __new__(
        left: from_pyobject::IntoExpr,
        operator: &str,
        right: from_pyobject::IntoExpr,
    ) -> pyo3::PyClassInitializer<Self> {
        let val = expr::Binary {
            left: left.0,
            operator: expr::BinaryOperator::from(operator),
            right: right.0,
        };
        pyo3::PyClassInitializer::from(PyExpr(expr::Expr::new(val))).add_subclass(Self)
    }

    // Similar to SQLAlchemy BinaryExpression.__bool__
    fn __bool__(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<bool> {
        let inner = Self::to_inner(&slf);

        match inner.operator {
            expr::BinaryOperator::Eq => inner.right.python_eq(slf.py(), &inner.left),
            expr::BinaryOperator::NotEq => inner.right.python_eq(slf.py(), &inner.left).map(|x| !x),
            _ => Err(pyo3::exceptions::PyTypeError::new_err(
                "Boolean value of this clause is not defined",
            )),
        }
    }

    fn get_left(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        Self::to_inner(&slf).left.clone()
    }

    fn get_operator(slf: pyo3::PyRef<'_, Self>) -> String {
        Self::to_inner(&slf).operator.as_ref().to_string()
    }

    fn get_right(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        Self::to_inner(&slf).right.clone()
    }
}

#[pyo3::pymethods]
impl PyFunction {
    #[new]
    #[pyo3(signature = (name, /, *args, distinct = false))]
    fn __new__(
        name: from_pyobject::IntoIdent,
        args: pyutils::ArgsType<'_>,
        distinct: bool,
    ) -> Result<pyo3::PyClassInitializer<Self>, error::Error> {
        use pyo3::types::PyAnyMethods;
        use pyo3::types::PyTupleMethods;

        let mut extracted = Vec::with_capacity(args.len());
        for item in args.iter() {
            extracted.push(item.extract::<from_pyobject::IntoExpr>()?.0);
        }

        let val = expr::Function {
            name: name.0,
            distinct,
            args: extracted,
            filter: None,
            null_treatment: None,
        };
        Ok(pyo3::PyClassInitializer::from(PyExpr(expr::Expr::new(val))).add_subclass(Self))
    }

    /// Return a copy whose filter predicate is `predicate`.
    fn filter(slf: pyo3::PyRef<'_, Self>, predicate: from_pyobject::IntoExpr) -> expr::Expr {
        let mut copy = Self::to_inner(&slf).clone();
        copy.filter = Some(predicate.0);
        expr::Expr::new(copy)
    }

    /// Return a copy that writes `IGNORE NULLS`.
    fn ignore_nulls(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        let mut copy = Self::to_inner(&slf).clone();
        copy.null_treatment = Some(expr::NullTreatment::IgnoreNulls);
        expr::Expr::new(copy)
    }

    /// Return a copy that writes `RESPECT NULLS`.
    fn respect_nulls(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        let mut copy = Self::to_inner(&slf).clone();
        copy.null_treatment = Some(expr::NullTreatment::RespectNulls);
        expr::Expr::new(copy)
    }

    /// The function name.
    fn get_name(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        let inner = Self::to_inner(&slf);
        expr::Expr::new(inner.name.clone())
    }

    /// Whether the call writes `DISTINCT`.
    fn get_distinct(slf: pyo3::PyRef<'_, Self>) -> bool {
        Self::to_inner(&slf).distinct
    }

    /// The argument expressions.
    fn get_args<'py>(slf: pyo3::PyRef<'py, Self>) -> pyo3::PyResult<pyutils::BoundObject<'py>> {
        use pyo3::IntoPyObject;

        let py = slf.py();
        let inner = Self::to_inner(&slf);

        unsafe {
            pyutils::iterator_to_tuple(
                slf.py(),
                inner.args.len() as isize,
                inner.args.iter().map(|x| x.clone().into_pyobject(py).map(|x| x.into_ptr())),
            )
        }
    }

    /// The filter predicate, or `None`.
    fn get_filter(slf: pyo3::PyRef<'_, Self>) -> Option<expr::Expr> {
        Self::to_inner(&slf).filter.clone()
    }

    /// `IGNORE NULLS`, `RESPECT NULLS`, or `None`.
    fn get_null_treatment(slf: pyo3::PyRef<'_, Self>) -> Option<&'static str> {
        Self::to_inner(&slf).null_treatment.map(Into::into)
    }
}

#[pyo3::pymethods]
impl PyIsEqual {
    #[new]
    #[pyo3(signature = (expr, kind, /, *, negated = false))]
    fn __new__(
        expr: from_pyobject::IntoExpr,
        kind: from_pyobject::IntoFromStr<expr::IsKind>,
        negated: bool,
    ) -> Result<pyo3::PyClassInitializer<Self>, error::ExtractError> {
        let val = expr::IsEqual { expr: expr.0, negated, kind: kind.0 };

        Ok(pyo3::PyClassInitializer::from(PyExpr(expr::Expr::new(val))).add_subclass(Self))
    }

    fn get_expr(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        Self::to_inner(&slf).expr.clone()
    }

    fn get_kind(slf: pyo3::PyRef<'_, Self>) -> &'static str {
        Self::to_inner(&slf).kind.into()
    }

    fn get_negated(slf: pyo3::PyRef<'_, Self>) -> bool {
        Self::to_inner(&slf).negated
    }
}

#[pyo3::pymethods]
impl PyIsDistinctFrom {
    #[new]
    #[pyo3(signature = (left, right, /, *, negated = false))]
    fn __new__(
        left: from_pyobject::IntoExpr,
        right: from_pyobject::IntoExpr,
        negated: bool,
    ) -> pyo3::PyClassInitializer<Self> {
        let val = expr::IsDistinctFrom { left: left.0, right: right.0, negated };
        pyo3::PyClassInitializer::from(PyExpr(expr::Expr::new(val))).add_subclass(Self)
    }

    fn get_left(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        Self::to_inner(&slf).left.clone()
    }

    fn get_right(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        Self::to_inner(&slf).right.clone()
    }

    fn get_negated(slf: pyo3::PyRef<'_, Self>) -> bool {
        Self::to_inner(&slf).negated
    }
}

#[pyo3::pymethods]
impl PyIsIn {
    #[new]
    #[pyo3(signature = (expr, list, /, *, negated = false))]
    fn __new__(
        expr: from_pyobject::IntoExpr,
        list: from_pyobject::IntoExpr<false, true>,
        negated: bool,
    ) -> pyo3::PyClassInitializer<Self> {
        let val = expr::IsIn { expr: expr.0, list: list.0, negated };
        pyo3::PyClassInitializer::from(PyExpr(expr::Expr::new(val))).add_subclass(Self)
    }

    fn get_expr(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        Self::to_inner(&slf).expr.clone()
    }

    fn get_list(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        Self::to_inner(&slf).list.clone()
    }

    fn get_negated(slf: pyo3::PyRef<'_, Self>) -> bool {
        Self::to_inner(&slf).negated
    }
}

#[pyo3::pymethods]
impl PyCast {
    #[new]
    #[pyo3(signature = (expr, data_type_name, /,))]
    fn __new__(
        expr: from_pyobject::IntoExpr,
        data_type_name: from_pyobject::IntoDataType,
    ) -> pyo3::PyClassInitializer<Self> {
        let val = expr::Cast { expr: expr.0, data_type_name: data_type_name.0 };
        pyo3::PyClassInitializer::from(PyExpr(expr::Expr::new(val))).add_subclass(Self)
    }

    fn get_expr(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        Self::to_inner(&slf).expr.clone()
    }

    fn get_data_type_name(slf: pyo3::PyRef<'_, Self>) -> String {
        Self::to_inner(&slf).data_type_name.as_str().to_owned()
    }
}

#[pyo3::pymethods]
impl PyBetween {
    #[new]
    #[pyo3(signature = (expr, low, high, /, *, negated = false))]
    fn __new__(
        expr: from_pyobject::IntoExpr,
        low: from_pyobject::IntoExpr,
        high: from_pyobject::IntoExpr,
        negated: bool,
    ) -> pyo3::PyClassInitializer<Self> {
        let val = expr::Between { expr: expr.0, low: low.0, high: high.0, negated };
        pyo3::PyClassInitializer::from(PyExpr(expr::Expr::new(val))).add_subclass(Self)
    }

    fn get_expr(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        Self::to_inner(&slf).expr.clone()
    }

    fn get_low(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        Self::to_inner(&slf).low.clone()
    }

    fn get_high(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        Self::to_inner(&slf).high.clone()
    }

    fn get_negated(slf: pyo3::PyRef<'_, Self>) -> bool {
        Self::to_inner(&slf).negated
    }
}

#[pyo3::pymethods]
impl PyTrim {
    #[new]
    #[pyo3(signature = (expr, /, *, r#where = from_pyobject::IntoFromStr(expr::TrimWhere::Both), characters = None))]
    fn __new__(
        expr: from_pyobject::IntoExpr,
        r#where: from_pyobject::IntoFromStr<expr::TrimWhere>,
        characters: Option<from_pyobject::IntoExpr>,
    ) -> Result<pyo3::PyClassInitializer<Self>, error::ExtractError> {
        let val =
            expr::Trim { expr: expr.0, where_: r#where.0, characters: characters.map(|x| x.0) };

        Ok(pyo3::PyClassInitializer::from(PyExpr(expr::Expr::new(val))).add_subclass(Self))
    }

    fn get_expr(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        Self::to_inner(&slf).expr.clone()
    }

    fn get_where(slf: pyo3::PyRef<'_, Self>) -> &'static str {
        Self::to_inner(&slf).where_.into()
    }

    fn get_characters(slf: pyo3::PyRef<'_, Self>) -> Option<expr::Expr> {
        Self::to_inner(&slf).characters.clone()
    }
}

#[pyo3::pymethods]
impl PyCase {
    #[new]
    #[pyo3(signature = (operand = None, /))]
    fn __new__(operand: Option<from_pyobject::IntoExpr>) -> pyo3::PyClassInitializer<Self> {
        let val = expr::Case { operand: operand.map(|x| x.0), when: vec![], else_: None };
        pyo3::PyClassInitializer::from(PyExpr(expr::Expr::new(val))).add_subclass(Self)
    }

    fn when(
        slf: pyo3::PyRef<'_, Self>,
        when: from_pyobject::IntoExpr,
        then: from_pyobject::IntoExpr,
    ) -> expr::Expr {
        let mut copy = Self::to_inner(&slf).clone();
        copy.when.push((when.0, then.0));
        expr::Expr::new(copy)
    }

    fn else_(slf: pyo3::PyRef<'_, Self>, result: from_pyobject::IntoExpr) -> expr::Expr {
        let mut copy = Self::to_inner(&slf).clone();
        copy.else_ = Some(result.0);
        expr::Expr::new(copy)
    }

    fn get_operand(slf: pyo3::PyRef<'_, Self>) -> Option<expr::Expr> {
        Self::to_inner(&slf).operand.clone()
    }

    fn get_when<'py>(slf: pyo3::PyRef<'py, Self>) -> pyo3::PyResult<pyutils::BoundObject<'py>> {
        let py = slf.py();
        let inner = Self::to_inner(&slf);

        unsafe {
            pyutils::iterator_to_tuple(
                py,
                inner.when.len() as isize,
                inner.when.iter().map(|x| {
                    pyo3::types::PyTuple::new(py, [x.0.clone(), x.1.clone()]).map(|x| x.into_ptr())
                }),
            )
        }
    }

    fn get_else(slf: pyo3::PyRef<'_, Self>) -> Option<expr::Expr> {
        Self::to_inner(&slf).else_.clone()
    }
}

#[inline(always)]
fn normalize_like_pattern(pattern: expr::Expr) -> pyo3::PyResult<expr::LikePatternKind> {
    match pattern.as_ref() {
        expr::ExprData::Tuple(v) => {
            if v.0.is_empty() {
                Err(pyo3::exceptions::PyValueError::new_err(
                    "At least one pattern is required for LIKE ANY",
                ))
            } else if v.0.len() == 1 {
                Ok(expr::LikePatternKind::One(v.0[0].clone()))
            } else {
                Ok(expr::LikePatternKind::Any(v.0.clone()))
            }
        }
        _ => Ok(expr::LikePatternKind::One(pattern)),
    }
}

#[pyo3::pymethods]
impl PyLike {
    #[new]
    #[pyo3(signature = (expr, pattern, /, *, escape = None, negated = false, case_insensitive = false))]
    fn __new__(
        expr: from_pyobject::IntoExpr,
        pattern: from_pyobject::IntoExpr<false, true>,
        escape: Option<char>,
        negated: bool,
        case_insensitive: bool,
    ) -> pyo3::PyResult<pyo3::PyClassInitializer<Self>> {
        let val = expr::Like {
            case_insensitive,
            negated,
            expr: expr.0,
            pattern: normalize_like_pattern(pattern.0)?,
            escape,
        };
        Ok(pyo3::PyClassInitializer::from(PyExpr(expr::Expr::new(val))).add_subclass(Self))
    }

    fn get_expr(slf: pyo3::PyRef<'_, Self>) -> expr::Expr {
        Self::to_inner(&slf).expr.clone()
    }

    fn get_pattern<'py>(slf: pyo3::PyRef<'py, Self>) -> pyo3::PyResult<pyutils::BoundObject<'py>> {
        use pyo3::IntoPyObject;

        let py = slf.py();
        let inner = Self::to_inner(&slf);

        match &inner.pattern {
            expr::LikePatternKind::One(p) => p.clone().into_pyobject(py),
            expr::LikePatternKind::Any(p) => unsafe {
                pyutils::iterator_to_tuple(
                    slf.py(),
                    p.len() as isize,
                    p.iter().map(|x| x.clone().into_pyobject(py).map(|x| x.into_ptr())),
                )
            },
        }
    }

    fn get_negated(slf: pyo3::PyRef<'_, Self>) -> bool {
        Self::to_inner(&slf).negated
    }

    fn get_case_insensitive(slf: pyo3::PyRef<'_, Self>) -> bool {
        Self::to_inner(&slf).case_insensitive
    }

    fn get_escape(slf: pyo3::PyRef<'_, Self>) -> Option<char> {
        Self::to_inner(&slf).escape
    }
}

#[pyo3::pymethods]
impl PyCustom {
    #[new]
    #[pyo3(signature = (sql, *args))]
    fn __new__(
        sql: String,
        args: pyutils::ArgsType<'_>,
    ) -> Result<pyo3::PyClassInitializer<Self>, error::Error> {
        use pyo3::types::PyAnyMethods;
        use pyo3::types::PyTupleMethods;

        let mut extracted = Vec::with_capacity(args.len());

        for item in args.iter() {
            extracted.push(item.extract::<from_pyobject::IntoExpr>()?.0);
        }

        let val = expr::Custom { sql: sql.into(), args: extracted };
        Ok(pyo3::PyClassInitializer::from(PyExpr(expr::Expr::new(val))).add_subclass(Self))
    }

    fn get_sql(slf: pyo3::PyRef<'_, Self>) -> String {
        Self::to_inner(&slf).sql.to_string()
    }

    fn get_args<'py>(slf: pyo3::PyRef<'py, Self>) -> pyo3::PyResult<pyutils::BoundObject<'py>> {
        let py = slf.py();
        let inner = Self::to_inner(&slf);

        unsafe {
            pyutils::iterator_to_tuple(
                slf.py(),
                inner.args.len() as isize,
                inner.args.iter().map(|x| x.clone().into_pyobject(py).map(|x| x.into_ptr())),
            )
        }
    }
}

/// `None`, exact `bool`, or exact `str` → an `IS` expression.
fn extract_is_kind<'py>(
    kind: &pyutils::BoundObject<'py>,
) -> Result<expr::IsKind, error::ExtractError> {
    use std::str::FromStr;

    let ptr = kind.as_ptr();

    // SAFETY: `ptr` is a live borrowed object and this runs with the GIL held.
    // The checks only read the type tag. The string borrow lasts until `new_base` returns.
    unsafe {
        if pyo3::ffi::Py_IsNone(ptr) == 1 {
            return Ok(expr::IsKind::Null);
        }

        if pyo3::ffi::PyBool_Check(ptr) == 1 {
            if ptr == pyo3::ffi::Py_True() {
                return Ok(expr::IsKind::True);
            } else {
                return Ok(expr::IsKind::False);
            }
        }

        if pyo3::ffi::PyUnicode_CheckExact(ptr) == 1 {
            let raw = pyutils::borrow_py_str_buffer(kind.py(), kind.as_ptr())?;
            return expr::IsKind::from_str(raw)
                .map_err(|_| error::ExtractError::matching_variant_not_found(raw));
        }

        Err(error::ExtractError::type_mismatch(
            "None, bool, or str",
            pyutils::get_type_name(kind.py(), kind.as_ptr()),
        ))
    }
}

#[pyo3::pymethods]
impl PyExpr {
    // ===== Binary Expressions =====

    /// e.g. `a + b`
    fn __add__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::Add,
            right: other.0.clone(),
        })
    }

    /// e.g. `b + a`
    fn __radd__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            right: self.0.clone(),
            operator: expr::BinaryOperator::Add,
            left: other.0.clone(),
        })
    }

    /// e.g. `a - b`
    fn __sub__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::Sub,
            right: other.0.clone(),
        })
    }

    /// e.g. `b - a`
    fn __rsub__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            right: self.0.clone(),
            operator: expr::BinaryOperator::Sub,
            left: other.0.clone(),
        })
    }

    /// e.g. `a * b`
    fn __mul__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::Mul,
            right: other.0.clone(),
        })
    }

    /// e.g. `b * a`
    fn __rmul__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            right: self.0.clone(),
            operator: expr::BinaryOperator::Mul,
            left: other.0.clone(),
        })
    }

    /// e.g. `a / b`
    fn __truediv__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::Div,
            right: other.0.clone(),
        })
    }

    /// e.g. `b / a`
    fn __rtruediv__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            right: self.0.clone(),
            operator: expr::BinaryOperator::Div,
            left: other.0.clone(),
        })
    }

    /// e.g. `a % b`
    fn __mod__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::Mod,
            right: other.0.clone(),
        })
    }

    /// e.g. `b % a`
    fn __rmod__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            right: self.0.clone(),
            operator: expr::BinaryOperator::Mod,
            left: other.0.clone(),
        })
    }

    /// e.g. `a = b`
    fn __eq__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::Eq,
            right: other.0.clone(),
        })
    }

    /// e.g. `a <> b`
    fn __ne__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::NotEq,
            right: other.0.clone(),
        })
    }

    /// e.g. `a < b`
    fn __lt__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::Lt,
            right: other.0.clone(),
        })
    }

    /// e.g. `a <= b`
    fn __le__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::LtEq,
            right: other.0.clone(),
        })
    }

    /// e.g. `a > b`
    fn __gt__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::Gt,
            right: other.0.clone(),
        })
    }

    /// e.g. `a >= b`
    fn __ge__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::GtEq,
            right: other.0.clone(),
        })
    }

    /// e.g. `a & b`
    fn __and__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::And,
            right: other.0.clone(),
        })
    }

    /// e.g. `b & a`
    fn __rand__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            right: self.0.clone(),
            operator: expr::BinaryOperator::And,
            left: other.0.clone(),
        })
    }

    /// e.g. `a & b`
    fn __or__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::Or,
            right: other.0.clone(),
        })
    }

    /// e.g. `b & a`
    fn __ror__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            right: self.0.clone(),
            operator: expr::BinaryOperator::Or,
            left: other.0.clone(),
        })
    }

    /// e.g. `a & b`
    fn bit_and(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::BitAnd,
            right: other.0.clone(),
        })
    }

    /// e.g. `a | b`
    fn bit_or(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::BitOr,
            right: other.0.clone(),
        })
    }

    /// e.g. `a ^ b`
    fn bit_xor(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::BitXor,
            right: other.0.clone(),
        })
    }

    /// e.g. `a << b`
    fn __lshift__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::LShift,
            right: other.0.clone(),
        })
    }

    /// e.g. `b << a`
    fn __rlshift__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            right: self.0.clone(),
            operator: expr::BinaryOperator::LShift,
            left: other.0.clone(),
        })
    }

    /// e.g. `a >> b`
    fn __rshift__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::RShift,
            right: other.0.clone(),
        })
    }

    /// e.g. `b >> a`
    fn __rrshift__(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            right: self.0.clone(),
            operator: expr::BinaryOperator::RShift,
            left: other.0.clone(),
        })
    }

    /// e.g. `a || b`
    fn concat(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Binary {
            left: self.0.clone(),
            operator: expr::BinaryOperator::StringConcat,
            right: other.0.clone(),
        })
    }

    // ===== Unary =====

    /// e.g. `-a`
    fn __neg__(&self) -> expr::Expr {
        expr::Expr::new(expr::Unary { operator: expr::UnaryOperator::Minus, expr: self.0.clone() })
    }

    /// e.g. `+a`
    fn __pos__(&self) -> expr::Expr {
        expr::Expr::new(expr::Unary { operator: expr::UnaryOperator::Plus, expr: self.0.clone() })
    }

    /// e.g. `NOT a`
    fn not_(&self) -> expr::Expr {
        expr::Expr::new(expr::Unary { operator: expr::UnaryOperator::Not, expr: self.0.clone() })
    }

    /// e.g. `~a`
    fn bit_not(&self) -> expr::Expr {
        expr::Expr::new(expr::Unary { operator: expr::UnaryOperator::BitNot, expr: self.0.clone() })
    }

    // ===== Between ======

    /// e.g. `a BETWEEN b AND c`
    fn between(&self, low: from_pyobject::IntoExpr, high: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::Between {
            expr: self.0.clone(),
            negated: false,
            low: low.0,
            high: high.0,
        })
    }

    /// e.g. `a NOT BETWEEN b AND c`
    fn not_between(
        &self,
        low: from_pyobject::IntoExpr,
        high: from_pyobject::IntoExpr,
    ) -> expr::Expr {
        expr::Expr::new(expr::Between {
            expr: self.0.clone(),
            negated: true,
            low: low.0,
            high: high.0,
        })
    }

    // ===== IsEqual =====

    /// e.g. `a IS [kind]`
    fn is_<'py>(&self, kind: pyutils::BoundObject<'py>) -> Result<expr::Expr, error::ExtractError> {
        let val =
            expr::IsEqual { expr: self.0.clone(), negated: false, kind: extract_is_kind(&kind)? };

        Ok(expr::Expr::new(val))
    }

    /// e.g. `a IS NOT [kind]`
    fn is_not<'py>(
        &self,
        kind: pyutils::BoundObject<'py>,
    ) -> Result<expr::Expr, error::ExtractError> {
        let val =
            expr::IsEqual { expr: self.0.clone(), negated: true, kind: extract_is_kind(&kind)? };

        Ok(expr::Expr::new(val))
    }

    // ===== IsDistinctFrom =====

    /// e.g. `a IS DISTINCT FROM b`
    fn is_distinct_from(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::IsDistinctFrom {
            left: self.0.clone(),
            negated: false,
            right: other.0,
        })
    }

    /// e.g. `a IS NOT DISTINCT FROM b`
    fn is_not_distinct_from(&self, other: from_pyobject::IntoExpr) -> expr::Expr {
        expr::Expr::new(expr::IsDistinctFrom {
            left: self.0.clone(),
            negated: true,
            right: other.0,
        })
    }

    // ===== IsIn =====

    /// e.g. `a IN (b, c, ...)`
    fn is_in(&self, list: from_pyobject::IntoExpr<false, true>) -> expr::Expr {
        expr::Expr::new(expr::IsIn { expr: self.0.clone(), negated: false, list: list.0 })
    }

    /// e.g. `a NOT IN (b, c, ...)`
    fn is_not_in(&self, list: from_pyobject::IntoExpr<false, true>) -> expr::Expr {
        expr::Expr::new(expr::IsIn { expr: self.0.clone(), negated: true, list: list.0 })
    }

    // ===== Like =====

    /// e.g. `a LIKE 'a%'`
    #[pyo3(signature = (pattern, /, *, escape = None, case_insensitive = false))]
    fn like(
        &self,
        pattern: from_pyobject::IntoExpr<false, true>,
        escape: Option<char>,
        case_insensitive: bool,
    ) -> pyo3::PyResult<expr::Expr> {
        let val = expr::Like {
            case_insensitive,
            negated: false,
            expr: self.0.clone(),
            pattern: normalize_like_pattern(pattern.0)?,
            escape,
        };
        Ok(expr::Expr::new(val))
    }

    /// e.g. `a NOT LIKE 'a%'`
    #[pyo3(signature = (pattern, /, *, escape = None, case_insensitive = false))]
    fn not_like(
        &self,
        pattern: from_pyobject::IntoExpr<false, true>,
        escape: Option<char>,
        case_insensitive: bool,
    ) -> pyo3::PyResult<expr::Expr> {
        let val = expr::Like {
            case_insensitive,
            negated: true,
            expr: self.0.clone(),
            pattern: normalize_like_pattern(pattern.0)?,
            escape,
        };
        Ok(expr::Expr::new(val))
    }

    // ===== Cast =====

    /// e.g. `CAST(a AS int)`
    fn cast_as(&self, data_type_name: from_pyobject::IntoDataType) -> expr::Expr {
        expr::Expr::new(expr::Cast { expr: self.0.clone(), data_type_name: data_type_name.0 })
    }

    // ===== Trim ======

    /// e.g. `TRIM(a)`
    #[pyo3(signature = (*, r#where = from_pyobject::IntoFromStr(expr::TrimWhere::Both), characters = None))]
    fn trim(
        &self,
        r#where: from_pyobject::IntoFromStr<expr::TrimWhere>,
        characters: Option<from_pyobject::IntoExpr>,
    ) -> expr::Expr {
        expr::Expr::new(expr::Trim {
            expr: self.0.clone(),
            where_: r#where.0,
            characters: characters.map(|x| x.0),
        })
    }

    /// Render this expression as a parameterized statement.
    fn prepare<'py>(
        &self,
        dialect: pyo3::Bound<'py, super::dialects::PyDialect>,
    ) -> pyo3::PyResult<(String, pyutils::BoundObject<'py>)> {
        use crate::traits::write_sql::Parameterized;

        let (sql, params) = Parameterized::from_write_sql(
            dialect.py(),
            128,
            self.0.as_ref(),
            dialect.get().as_ref(),
        )?
        .into_parts();

        let params = unsafe {
            pyutils::iterator_to_tuple(
                dialect.py(),
                params.len() as isize,
                params.into_iter().map(|x| Ok(x.into_ptr())),
            )?
        };
        Ok((sql, params))
    }

    /// Render this expression as raw SQL (values inlined as literals).
    fn to_sql(
        &self,
        dialect: pyo3::Bound<'_, super::dialects::PyDialect>,
    ) -> Result<String, error::Error> {
        use crate::traits::write_sql::Buffered;

        Buffered::from_write_sql(dialect.py(), 128, self.0.as_ref(), dialect.get().as_ref())
            .map(Buffered::into_string)
    }

    fn __repr__(slf: pyo3::PyRef<'_, Self>) -> pyo3::PyResult<String> {
        use crate::traits::PythonRepr;

        slf.0.python_repr(slf.py()).map(|x| x.into_string())
    }
}

macro_rules! map_into_pyobject {
    (
        $self:expr,
        $py:expr,
        $($name:ident => $type:path,)+
    ) => {
        match $self.as_ref() {
            $(
                expr::ExprData::$name(..) => pyo3::Bound::new(
                    $py,
                    pyo3::PyClassInitializer::from(PyExpr($self)).add_subclass($type),
                ).map(pyo3::Bound::into_any),
            )+
        }
    };
}

impl<'py> pyo3::IntoPyObject<'py> for expr::Expr {
    type Target = pyo3::PyAny;
    type Output = pyo3::Bound<'py, Self::Target>;
    type Error = pyo3::PyErr;

    fn into_pyobject(self, py: pyo3::prelude::Python<'py>) -> Result<Self::Output, Self::Error> {
        map_into_pyobject!(
            self,
            py,
            Ident => PyIdent,
            Value => PyValue,
            Tuple => PyTuple,
            Unary => PyUnary,
            Binary => PyBinary,
            Function => PyFunction,
            IsEqual => PyIsEqual,
            IsDistinctFrom => PyIsDistinctFrom,
            IsIn => PyIsIn,
            Cast => PyCast,
            Between => PyBetween,
            Trim => PyTrim,
            Case => PyCase,
            Like => PyLike,
            Custom => PyCustom,
        )
    }
}
