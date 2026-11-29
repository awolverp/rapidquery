use crate::ast::expr;

impl super::PythonRepr for expr::Ident {
    type Error = std::convert::Infallible;

    fn python_repr(
        &self,
        _py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("Ident");

        for part in self.parts() {
            match part {
                expr::IdentPart::Quote(name) => {
                    fmt.positional(name.as_str());
                }
                expr::IdentPart::Unquote(name) => {
                    let mut unquote = rapidquery_internal::repr::ReprFormatter::new_call("Unquote");
                    unquote.positional(name.as_str());
                    fmt.positional(unquote);
                }
                expr::IdentPart::Asterisk => {
                    fmt.positional_raw("Asterisk");
                }
            }
        }

        Ok(fmt)
    }
}

impl super::PythonRepr for expr::ValueSerializer {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        use pyo3::types::PyAnyMethods;
        use pyo3::types::PyStringMethods;

        let fmt = {
            match self {
                expr::ValueSerializer::Integer => {
                    rapidquery_internal::repr::ReprFormatter::new_call("IntegerSerializer")
                }
                expr::ValueSerializer::Float => {
                    rapidquery_internal::repr::ReprFormatter::new_call("FloatSerializer")
                }
                expr::ValueSerializer::Boolean => {
                    rapidquery_internal::repr::ReprFormatter::new_call("BooleanSerializer")
                }
                expr::ValueSerializer::String => {
                    rapidquery_internal::repr::ReprFormatter::new_call("StringSerializer")
                }
                expr::ValueSerializer::Uuid => {
                    rapidquery_internal::repr::ReprFormatter::new_call("UuidSerializer")
                }
                expr::ValueSerializer::Bytes => {
                    rapidquery_internal::repr::ReprFormatter::new_call("BytesSerializer")
                }
                expr::ValueSerializer::Bit => {
                    rapidquery_internal::repr::ReprFormatter::new_call("BitSerializer")
                }
                expr::ValueSerializer::Json => {
                    rapidquery_internal::repr::ReprFormatter::new_call("JsonSerializer")
                }
                expr::ValueSerializer::Date => {
                    rapidquery_internal::repr::ReprFormatter::new_call("DateSerializer")
                }
                expr::ValueSerializer::Time => {
                    rapidquery_internal::repr::ReprFormatter::new_call("TimeSerializer")
                }
                expr::ValueSerializer::Datetime => {
                    rapidquery_internal::repr::ReprFormatter::new_call("DatetimeSerializer")
                }
                expr::ValueSerializer::Unspecified => {
                    rapidquery_internal::repr::ReprFormatter::new_call("UnspecifiedSerializer")
                }
                expr::ValueSerializer::Array(x) => {
                    let mut arr =
                        rapidquery_internal::repr::ReprFormatter::new_call("ArraySerializer");

                    arr.positional(x.python_repr(py)?);
                    arr
                }
                expr::ValueSerializer::Custom(x) => {
                    let mut cust =
                        rapidquery_internal::repr::ReprFormatter::new_call("CustomSerializer");

                    cust.positional(x.bind(py).repr()?.to_string_lossy());
                    cust
                }
            }
        };

        Ok(fmt)
    }
}

impl super::PythonRepr for expr::Value {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        use pyo3::types::PyAnyMethods;
        use pyo3::types::PyStringMethods;

        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("Value");

        fmt.positional(self.object.bind(py).repr()?.to_string_lossy())
            .positional(self.ser.python_repr(py)?);

        Ok(fmt)
    }
}

impl super::PythonRepr for expr::Tuple {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("Tuple");

        for item in self.0.iter() {
            fmt.positional(item.python_repr(py)?);
        }

        Ok(fmt)
    }
}

impl super::PythonRepr for expr::Unary {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("Unary");

        fmt.positional(Into::<&'static str>::into(self.operator))
            .positional(self.expr.python_repr(py)?);

        Ok(fmt)
    }
}

impl super::PythonRepr for expr::Binary {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("Binary");

        fmt.positional(self.left.python_repr(py)?)
            .positional(self.operator.as_ref())
            .positional(self.right.python_repr(py)?)
            .close();

        Ok(fmt)
    }
}

impl super::PythonRepr for expr::Function {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("Function");

        fmt.positional(self.name.python_repr(py)?);

        for arg in &self.args {
            fmt.positional(arg.python_repr(py)?);
        }

        fmt.keyword_true("distinct", self.distinct).close();

        match self.null_treatment {
            Some(expr::NullTreatment::IgnoreNulls) => {
                fmt.append_suffix(".ignore_nulls()");
            }
            Some(expr::NullTreatment::RespectNulls) => {
                fmt.append_suffix(".respect_nulls()");
            }
            None => {}
        }

        if let Some(filter) = &self.filter {
            fmt.append_call("filter").positional(filter.python_repr(py)?);
        }

        Ok(fmt)
    }
}

impl super::PythonRepr for expr::IsEqual {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("IsEqual");

        fmt.positional(self.expr.python_repr(py)?)
            .positional(Into::<&'static str>::into(self.kind))
            .keyword_true("negated", self.negated);

        Ok(fmt)
    }
}

impl super::PythonRepr for expr::IsDistinctFrom {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("IsDistinctFrom");

        fmt.positional(self.left.python_repr(py)?)
            .positional(self.right.python_repr(py)?)
            .keyword_true("negated", self.negated);

        Ok(fmt)
    }
}

impl super::PythonRepr for expr::IsIn {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("IsIn");

        fmt.positional(self.expr.python_repr(py)?)
            .positional(self.list.python_repr(py)?)
            .keyword_true("negated", self.negated);

        Ok(fmt)
    }
}

impl super::PythonRepr for expr::Cast {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("Cast");

        fmt.positional(self.expr.python_repr(py)?).positional(self.data_type_name.as_str());

        Ok(fmt)
    }
}

impl super::PythonRepr for expr::Between {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("Between");
        fmt.positional(self.expr.python_repr(py)?)
            .positional(self.low.python_repr(py)?)
            .positional(self.high.python_repr(py)?)
            .keyword_true("negated", self.negated);

        Ok(fmt)
    }
}

impl super::PythonRepr for expr::Trim {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let characters =
            self.characters.as_ref().map(|characters| characters.python_repr(py)).transpose()?;

        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("Trim");

        fmt.positional(self.expr.python_repr(py)?);

        if self.where_ != expr::TrimWhere::Both {
            fmt.keyword("where", Into::<&'static str>::into(self.where_));
        }

        fmt.keyword("characters", characters);
        Ok(fmt)
    }
}

impl super::PythonRepr for expr::Case {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let operand = self.operand.as_ref().map(|operand| operand.python_repr(py)).transpose()?;

        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("Case");
        fmt.positional(operand);

        for (when, then) in self.when.iter() {
            fmt.append_call("when")
                .positional(when.python_repr(py)?)
                .positional(then.python_repr(py)?);
        }

        if let Some(else_result) = &self.else_ {
            fmt.append_call("else_").positional(else_result.python_repr(py)?);
        }

        Ok(fmt)
    }
}

impl super::PythonRepr for expr::Like {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("Like");
        fmt.positional(self.expr.python_repr(py)?);

        match &self.pattern {
            expr::LikePatternKind::One(x) => {
                fmt.positional(x.python_repr(py)?);
            }
            expr::LikePatternKind::Any(x) => {
                let mut any = fmt.positional_tuple();
                for item in x.iter() {
                    any.positional(item.python_repr(py)?);
                }
                any.close();
            }
        }

        fmt.positional(self.escape)
            .keyword_true("case_insensitive", self.case_insensitive)
            .keyword_true("negated", self.negated);

        Ok(fmt)
    }
}

impl super::PythonRepr for expr::Custom {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("Custom");

        fmt.positional(self.sql.as_str());

        for arg in self.args.iter() {
            fmt.positional(arg.python_repr(py)?);
        }

        Ok(fmt)
    }
}

impl super::PythonRepr for expr::ExprData {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        match self {
            Self::Ident(x) => {
                let fmt = x.python_repr(py)?;
                Ok(fmt)
            }
            Self::Value(x) => x.python_repr(py),
            Self::Tuple(x) => x.python_repr(py),
            Self::Unary(x) => x.python_repr(py),
            Self::Binary(x) => x.python_repr(py),
            Self::Function(x) => x.python_repr(py),
            Self::IsEqual(x) => x.python_repr(py),
            Self::IsDistinctFrom(x) => x.python_repr(py),
            Self::IsIn(x) => x.python_repr(py),
            Self::Between(x) => x.python_repr(py),
            Self::Cast(x) => x.python_repr(py),
            Self::Trim(x) => x.python_repr(py),
            Self::Case(x) => x.python_repr(py),
            Self::Like(x) => x.python_repr(py),
            Self::Custom(x) => x.python_repr(py),
        }
    }
}
