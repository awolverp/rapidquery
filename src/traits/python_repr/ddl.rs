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
