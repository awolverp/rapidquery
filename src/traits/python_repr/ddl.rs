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
            .keyword("authorization", self.authorization.as_deref());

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

impl super::PythonRepr for ddl::DropTable {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("DropTable");

        fmt.positional(self.name.python_repr(py)?).keyword_true("if_exists", self.if_exists);

        Ok(fmt)
    }
}

impl super::PythonRepr for ddl::AlterType {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        match self {
            Self::Rename(c) => {
                let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("AlterTypeRename");

                fmt.positional(c.name.python_repr(py)?).positional(c.to_name.as_str());

                Ok(fmt)
            }
            Self::AddValue(c) => {
                let mut fmt =
                    rapidquery_internal::repr::ReprFormatter::new_call("AlterTypeAddValue");

                fmt.positional(c.name.python_repr(py)?).positional(c.value.as_str());

                if let Some(position) = &c.position {
                    let position_fmt = match position {
                        ddl::AlterTypeValuePosition::Before(value) => {
                            let mut position_fmt =
                                rapidquery_internal::repr::ReprFormatter::new_call(
                                    "AlterTypeValuePositionBefore",
                                );
                            position_fmt.positional(value.as_str());
                            position_fmt
                        }
                        ddl::AlterTypeValuePosition::After(value) => {
                            let mut position_fmt =
                                rapidquery_internal::repr::ReprFormatter::new_call(
                                    "AlterTypeValuePositionAfter",
                                );
                            position_fmt.positional(value.as_str());
                            position_fmt
                        }
                    };

                    fmt.keyword("position", position_fmt);
                }

                Ok(fmt)
            }
            Self::RenameValue(c) => {
                let mut fmt =
                    rapidquery_internal::repr::ReprFormatter::new_call("AlterTypeRenameValue");

                fmt.positional(c.name.python_repr(py)?)
                    .positional(c.old_value.as_str())
                    .positional(c.new_value.as_str());

                Ok(fmt)
            }
        }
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

        fmt.positional(self.name.as_str()).positional(self.table_name.python_repr(py)?);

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
        fmt.keyword("index_type", self.index_type.as_deref());

        Ok(fmt)
    }
}

impl super::PythonRepr for ddl::AlterIndex {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = match self {
            Self::Rename(_) => {
                rapidquery_internal::repr::ReprFormatter::new_call("AlterIndexRename")
            }
            Self::Rebuild(_) => {
                rapidquery_internal::repr::ReprFormatter::new_call("AlterIndexRebuild")
            }
        };

        fmt.positional(self.name().as_str()).positional(self.table_name().python_repr(py)?);

        match self {
            Self::Rename(c) => {
                fmt.positional(c.to_name.as_str());
            }
            Self::Rebuild(c) => {
                fmt.keyword_true("online", c.online);
            }
        }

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

        fmt.positional(self.name.as_str())
            .positional(self.table_name.python_repr(py)?)
            .keyword_true("if_exists", self.if_exists)
            .keyword("behavior", self.behavior.map(Into::<&'static str>::into));

        Ok(fmt)
    }
}

impl super::PythonRepr for ddl::Column {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("Column");

        fmt.positional(self.name.as_str())
            .positional(self.data_type.as_str())
            .keyword_true("primary_key", self.primary_key)
            .keyword_true("unique", self.unique)
            .keyword_false("nullable", self.nullable);

        if let Some(default) = &self.default {
            fmt.keyword("default", default.python_repr(py)?);
        }
        if let Some(check) = &self.check {
            fmt.keyword("check", check.python_repr(py)?);
        }

        fmt.keyword("comment", self.comment.as_deref())
            .keyword_true("auto_increment", self.auto_increment);

        if let Some(generated) = &self.generated {
            fmt.keyword("generated", generated.expression.python_repr(py)?);
            fmt.keyword("generated_type", generated.generated_type.map(Into::<&'static str>::into));
        }

        fmt.keyword("extra", self.extra.as_deref());

        Ok(fmt)
    }
}

impl super::PythonRepr for ddl::Constraint {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        match self {
            Self::Unique(c) => {
                let mut fmt =
                    rapidquery_internal::repr::ReprFormatter::new_call("UniqueConstraint");

                for col in &c.columns {
                    fmt.positional(col.as_str());
                }
                fmt.keyword("name", c.name.as_deref());
                Ok(fmt)
            }
            Self::PrimaryKey(c) => {
                let mut fmt =
                    rapidquery_internal::repr::ReprFormatter::new_call("PrimaryKeyConstraint");

                for col in &c.columns {
                    fmt.positional(col.as_str());
                }
                fmt.keyword("name", c.name.as_deref());
                Ok(fmt)
            }
            Self::ForeignKey(c) => {
                let mut fmt =
                    rapidquery_internal::repr::ReprFormatter::new_call("ForeignKeyConstraint");

                {
                    let mut lst = fmt.positional_list();
                    for col in &c.columns {
                        lst.positional(col.as_str());
                    }
                }
                fmt.positional(c.references.python_repr(py)?);
                {
                    let mut lst = fmt.positional_list();
                    for col in &c.ref_columns {
                        lst.positional(col.as_str());
                    }
                }
                fmt.keyword("name", c.name.as_deref())
                    .keyword("on_delete", c.on_delete.map(Into::<&'static str>::into))
                    .keyword("on_update", c.on_update.map(Into::<&'static str>::into));

                Ok(fmt)
            }
            Self::Check(c) => {
                let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("CheckConstraint");
                fmt.positional(c.expression.python_repr(py)?).keyword("name", c.name.as_deref());
                Ok(fmt)
            }
        }
    }
}

impl super::PythonRepr for ddl::CreateTable {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("CreateTable");

        fmt.positional(self.name.python_repr(py)?);

        for column in &self.columns {
            fmt.positional(column.python_repr(py)?);
        }
        for constraint in &self.constraints {
            fmt.positional(constraint.python_repr(py)?);
        }

        fmt.keyword_true("if_not_exists", self.if_not_exists)
            .keyword_true("temporary", self.temporary)
            .keyword("comment", self.comment.as_deref())
            .keyword("extra", self.extra.as_deref());

        Ok(fmt)
    }
}

impl super::PythonRepr for ddl::AlterTable {
    type Error = pyo3::PyErr;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        match self {
            Self::AddColumn(c) => {
                let mut fmt =
                    rapidquery_internal::repr::ReprFormatter::new_call("AlterTableAddColumn");

                fmt.positional(c.table_name.python_repr(py)?).positional(c.column.python_repr(py)?);
                Ok(fmt)
            }
            Self::DropColumn(c) => {
                let mut fmt =
                    rapidquery_internal::repr::ReprFormatter::new_call("AlterTableDropColumn");

                fmt.positional(c.table_name.python_repr(py)?).positional(c.name.as_str());
                Ok(fmt)
            }
            Self::RenameTable(c) => {
                let mut fmt =
                    rapidquery_internal::repr::ReprFormatter::new_call("AlterTableRenameTable");

                fmt.positional(c.table_name.python_repr(py)?).positional(c.name.as_str());
                Ok(fmt)
            }
            Self::RenameColumn(c) => {
                let mut fmt =
                    rapidquery_internal::repr::ReprFormatter::new_call("AlterTableRenameColumn");

                fmt.positional(c.table_name.python_repr(py)?)
                    .positional(c.from_name.as_str())
                    .positional(c.to_name.as_str());

                Ok(fmt)
            }
            Self::AddConstraint(c) => {
                let mut fmt =
                    rapidquery_internal::repr::ReprFormatter::new_call("AlterTableAddConstraint");

                fmt.positional(c.table_name.python_repr(py)?)
                    .positional(c.constraint.python_repr(py)?);

                Ok(fmt)
            }
            Self::DropConstraint(c) => {
                let mut fmt =
                    rapidquery_internal::repr::ReprFormatter::new_call("AlterTableDropConstraint");

                fmt.positional(c.table_name.python_repr(py)?).positional(c.name.as_str());
                Ok(fmt)
            }
        }
    }
}

impl super::PythonRepr for ddl::CreateType {
    type Error = std::convert::Infallible;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("CreateType");

        fmt.positional(self.name.python_repr(py)?);

        match &self.data_type {
            ddl::CreateTypeDataType::Type(dt) => {
                fmt.positional(dt.as_str());
            }
            ddl::CreateTypeDataType::Enum(values) => {
                let mut list = fmt.positional_list();
                for val in values {
                    list.positional(val.as_str());
                }
            }
            ddl::CreateTypeDataType::Struct(fields) => {
                let mut dict = fmt.positional_dict();
                for (name, dt) in fields {
                    dict.entry(name.as_str(), dt.as_str());
                }
            }
        }

        Ok(fmt)
    }
}

impl super::PythonRepr for ddl::DropType {
    type Error = std::convert::Infallible;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("DropType");

        fmt.positional(self.name.python_repr(py)?)
            .positional(Into::<&'static str>::into(self.kind))
            .keyword_true("if_exists", self.if_exists)
            .keyword("behavior", self.behavior.map(Into::<&'static str>::into));

        Ok(fmt)
    }
}

impl super::PythonRepr for ddl::CreateSequence {
    type Error = std::convert::Infallible;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("CreateSequence");

        fmt.positional(self.name.python_repr(py)?)
            .keyword_true("if_not_exists", self.if_not_exists)
            .keyword("start_with", self.start_with)
            .keyword("increment_by", self.increment_by)
            .keyword("min_value", self.min_value)
            .keyword("max_value", self.max_value)
            .keyword("cycle", self.cycle)
            .keyword("extra", self.extra.as_deref());

        Ok(fmt)
    }
}

impl super::PythonRepr for ddl::DropSequence {
    type Error = std::convert::Infallible;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("DropSequence");

        fmt.positional(self.name.python_repr(py)?).keyword_true("if_exists", self.if_exists);

        Ok(fmt)
    }
}

impl super::PythonRepr for ddl::AlterSequence {
    type Error = std::convert::Infallible;

    fn python_repr(
        &self,
        py: pyo3::Python,
    ) -> Result<rapidquery_internal::repr::ReprFormatter, Self::Error> {
        let mut fmt = rapidquery_internal::repr::ReprFormatter::new_call("AlterSequence");

        fmt.positional(self.name.python_repr(py)?)
            .keyword_true("if_exists", self.if_exists)
            .keyword("start_with", self.start_with)
            .keyword("increment_by", self.increment_by)
            .keyword("min_value", self.min_value)
            .keyword("max_value", self.max_value)
            .keyword("cycle", self.cycle)
            .keyword("extra", self.extra.as_deref());

        Ok(fmt)
    }
}
