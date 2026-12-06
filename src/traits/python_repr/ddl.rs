use crate::ast::ddl;

impl super::PythonRepr for ddl::CreateSchema {
    type Error = std::convert::Infallible;

    fn python_repr(
        &self,
        _py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("CreateSchema");

        fmt.positional(self.name.as_str())
            .keyword_true("if_not_exists", self.if_not_exists)
            .keyword("authorization", self.authorization.as_ref().map(arcstr::ArcStr::as_str));

        Ok(fmt)
    }
}

impl super::PythonRepr for ddl::DropSchema {
    type Error = std::convert::Infallible;

    fn python_repr(
        &self,
        _py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("CreateSchema");

        fmt.positional(self.name.as_str())
            .keyword_true("if_exists", self.if_exists)
            .keyword("behavior", self.behavior.map(Into::<&'static str>::into));

        Ok(fmt)
    }
}

impl super::PythonRepr for ddl::IndexColumn {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("IndexColumn");

        fmt.positional(self.column.python_repr(py)?);
        if matches!(self.order, ddl::Order::Desc) {
            fmt.keyword("order", "DESC");
        }

        Ok(fmt)
    }
}

impl super::PythonRepr for ddl::CreateIndex {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("CreateIndex");

        fmt.positional(self.name.as_str())
            .positional(self.table_name.python_repr(py).map_err(|e| match e {})?);

        {
            let mut list = fmt.positional_list();
            for column in &self.columns {
                list.positional(column.python_repr(py)?);
            }
        }

        fmt.keyword_true("unique", self.unique).keyword_true("if_not_exists", self.if_not_exists);

        if !self.include.is_empty() {
            let mut include = rapidquery_internal::repr::ReprFormatter::new_list();
            for name in &self.include {
                include.positional(name.as_str());
            }
            fmt.keyword("include", include);
        }

        if let Some(predicate) = &self.predicate {
            fmt.keyword("predicate", predicate.python_repr(py)?);
        }
        fmt.keyword("index_type", self.index_type.as_ref().map(arcstr::ArcStr::as_str));

        Ok(fmt)
    }
}

impl super::PythonRepr for ddl::DropIndex {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("DropIndex");

        fmt.positional(self.name.as_str());
        if let Some(table_name) = &self.table_name {
            fmt.keyword("table_name", table_name.python_repr(py).map_err(|e| match e {})?);
        }
        fmt.keyword_true("if_exists", self.if_exists)
            .keyword("behavior", self.behavior.map(Into::<&'static str>::into));

        Ok(fmt)
    }
}
