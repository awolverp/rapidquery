use crate::ast::expr;
use crate::dialects;
use crate::dialects::DialectExt;
use crate::error;

#[inline(always)]
fn write_operand<W: super::SQLWriter>(
    slf: &expr::ExprData,
    dialect: &dialects::Dialect,
    out: &mut W,
    parent_prec: u8,
    paren_if_equal: bool,
) -> error::Result<()> {
    let child_prec = slf.precedence();
    let paren = child_prec > parent_prec || (paren_if_equal && child_prec == parent_prec);

    if paren {
        out.write('(');
    }

    super::WriteSQL::write_sql(slf, dialect, out)?;

    if paren {
        out.write(')');
    }
    Ok(())
}

impl super::WriteSQL for expr::IdentPart {
    type Error = error::Error;

    #[inline]
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        match self {
            Self::Quote(name) => {
                dialect.write_identifier(out, name.as_str());
            }
            Self::Unquote(name) => {
                out.write_str(name.as_str());
            }
            Self::Asterisk => {
                out.write('*');
            }
        }
        Ok(())
    }
}

impl super::WriteSQL for expr::Ident {
    type Error = error::Error;

    #[inline(always)]
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        super::write_separated(dialect, out, self.parts(), ".")
    }
}

impl super::WriteSQL for expr::Value {
    type Error = error::Error;

    #[inline(always)]
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        out.write_value(dialect, &self.ser, &self.object)
    }
}

impl super::WriteSQL for expr::Tuple {
    type Error = error::Error;

    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        let tokens = dialect.tuple_tokens(false);

        if self.0.len() < tokens.min_length as usize {
            return Err(error::Error::write_sql_error(format!(
                "this dialect expects at least {} items for a tuple expression",
                tokens.min_length
            )));
        }

        out.write_str(tokens.start);
        super::write_separated(dialect, out, self.0.iter().map(std::ops::Deref::deref), ", ")?;
        out.write_str(tokens.end);
        Ok(())
    }
}

impl super::WriteSQL for expr::Unary {
    type Error = error::Error;

    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        match dialect.unary_operator_syntax(&self.operator) {
            dialects::abc::UnaryOperatorSyntax::GluedPrefix(x) => {
                out.write_str(x);
                write_operand(&self.expr, dialect, out, self.precedence(), true)
            }
            dialects::abc::UnaryOperatorSyntax::SpacedPrefix(x) => {
                out.write_str(x);
                out.write(' ');
                write_operand(&self.expr, dialect, out, self.precedence(), true)
            }
            dialects::abc::UnaryOperatorSyntax::Function(x) => {
                out.write_str(x);
                out.write('(');
                write_operand(&self.expr, dialect, out, self.precedence(), true)?;
                out.write(')');
                Ok(())
            }
            dialects::abc::UnaryOperatorSyntax::Unsupported => {
                let op: &'static str = self.operator.into();
                Err(error::Error::write_sql_error(format!(
                    "{op} operator is not supported by this dialect"
                )))
            }
        }
    }
}

impl super::WriteSQL for expr::Binary {
    type Error = error::Error;

    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        match dialect.binary_operator_syntax(&self.operator) {
            dialects::abc::BinaryOperatorSyntax::Infix(x) => {
                let prec = self.precedence();

                write_operand(&self.left, dialect, out, prec, true)?;
                out.write(' ');
                out.write_str(x);
                out.write(' ');
                write_operand(&self.right, dialect, out, prec, true)
            }
            dialects::abc::BinaryOperatorSyntax::Function(x) => {
                let prec = self.precedence();

                out.write_str(x);
                out.write('(');
                write_operand(&self.left, dialect, out, prec, false)?;
                out.write(',');
                write_operand(&self.right, dialect, out, prec, false)?;
                out.write(')');
                Ok(())
            }
            dialects::abc::BinaryOperatorSyntax::Unsupported => Err(error::Error::write_sql_error(
                format!("{} operator is not supported by this dialect", self.operator.as_ref()),
            )),
        }
    }
}

// "name"([DISTINCT] args [{IGNORE|RESPECT} NULLS] [WHERE expr])
// [FILTER ([WHERE] expr)] [{IGNORE|RESPECT} NULLS]
impl super::WriteSQL for expr::Function {
    type Error = error::Error;

    #[inline]
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        self.name.write_sql(dialect, out)?;

        let args_exists = !self.args.is_empty();

        out.write('(');
        if self.distinct && args_exists {
            out.write_str("DISTINCT ");
        }
        super::write_separated(dialect, out, self.args.iter().map(std::ops::Deref::deref), ", ")?;

        let config = dialect.config();

        if self.filter.is_some()
            && matches!(config.function_filter, dialects::abc::FunctionFilter::Unsupported)
        {
            return Err(error::Error::write_sql_error(
                "Function.filter feature is not supported by this dialect",
            ));
        }

        let (null_treatment_inside_paren, null_treatment_postfix): (Option<&str>, Option<&str>) =
            match (self.null_treatment, config.null_treatment) {
                (Some(x), dialects::abc::NullTreatment::Postfix) => (None, Some(x.into())),
                (Some(x), dialects::abc::NullTreatment::InsideParens) => (Some(x.into()), None),
                (
                    Some(expr::NullTreatment::RespectNulls),
                    dialects::abc::NullTreatment::Unsupported,
                ) => {
                    // dialects respect NULLs by default when `NullTreatment` is not supported
                    (None, None)
                }
                (None, _) => (None, None),
                _ => {
                    return Err(error::Error::write_sql_error(
                        "Function.null_treatment feature is not supported by this dialect",
                    ));
                }
            };

        if let Some(x) = null_treatment_inside_paren {
            if args_exists {
                out.write(' ');
            }
            out.write_str(x);
        }

        if let Some(x) = &self.filter
            && matches!(config.function_filter, dialects::abc::FunctionFilter::InsideWhere)
        {
            if args_exists {
                out.write(' ');
            }
            out.write_str("WHERE ");
            x.write_sql(dialect, out)?;
        }

        out.write(')');

        // FILTER, then postfix IGNORE/RESPECT NULLS (immediately before OVER).
        if let Some(x) = &self.filter
            && let dialects::abc::FunctionFilter::OutsideFilter { requires_where } =
                config.function_filter
        {
            if requires_where {
                out.write_str(" FILTER (WHERE ");
            } else {
                out.write_str(" FILTER (");
            }
            x.write_sql(dialect, out)?;
            out.write(')');
        }

        if let Some(x) = null_treatment_postfix {
            out.write(' ');
            out.write_str(x);
        }

        Ok(())
    }
}

impl super::WriteSQL for expr::IsEqual {
    type Error = error::Error;

    #[inline]
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        write_operand(&self.expr, dialect, out, self.precedence(), false)?;

        let config = dialect.config();

        match (config.boolean_format, self.kind) {
            (_, expr::IsKind::Null) => {
                if self.negated {
                    out.write_str(" IS NOT ");
                } else {
                    out.write_str(" IS ");
                }
                out.write_str("NULL");
            }
            (dialects::abc::BooleanFormat::Integer, expr::IsKind::False) => {
                if self.negated {
                    out.write_str(" <> ");
                } else {
                    out.write_str(" = ");
                }
                out.write('0');
            }
            (dialects::abc::BooleanFormat::Integer, expr::IsKind::True) => {
                if self.negated {
                    out.write_str(" <> ");
                } else {
                    out.write_str(" = ");
                }
                out.write('1');
            }
            (dialects::abc::BooleanFormat::Keyword, expr::IsKind::False) => {
                if self.negated {
                    out.write_str(" IS NOT ");
                } else {
                    out.write_str(" IS ");
                }
                out.write_str("FALSE");
            }
            (dialects::abc::BooleanFormat::Keyword, expr::IsKind::True) => {
                if self.negated {
                    out.write_str(" IS NOT ");
                } else {
                    out.write_str(" IS ");
                }
                out.write_str("TRUE");
            }
        }

        Ok(())
    }
}

impl super::WriteSQL for expr::IsDistinctFrom {
    type Error = error::Error;

    #[inline]
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        let config = dialect.config();

        match config.is_distinct_from {
            dialects::abc::IsDistinctFrom::Unsupported => Err(error::Error::write_sql_error(
                "IsDistinctFrom feature is not supported by this dialect",
            )),
            dialects::abc::IsDistinctFrom::Standard => {
                write_operand(&self.left, dialect, out, self.precedence(), false)?;

                if self.negated {
                    out.write_str(" IS NOT DISTINCT FROM ");
                } else {
                    out.write_str(" IS DISTINCT FROM ");
                }

                write_operand(&self.right, dialect, out, self.precedence(), false)
            }
            dialects::abc::IsDistinctFrom::NullSafeEqual => {
                // `<=>` is null-safe equal, i.e. `IS NOT DISTINCT FROM`.
                if !self.negated {
                    out.write_str("NOT (");
                }

                write_operand(&self.left, dialect, out, self.precedence(), false)?;

                out.write_str(" <=> ");

                write_operand(&self.right, dialect, out, self.precedence(), false)?;

                if !self.negated {
                    out.write(')');
                }
                Ok(())
            }
        }
    }
}

impl super::WriteSQL for expr::IsIn {
    type Error = error::Error;

    #[inline]
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        if let expr::ExprData::Tuple(v) = &*self.list
            && v.0.is_empty()
        {
            if self.negated {
                out.write_str("1 = 1");
            } else {
                out.write_str("1 = 0");
            }
            return Ok(());
        }

        // SQL Server ranks `AND` above `IN`/`BETWEEN`/`OR`, and those four share
        // a level evaluated left to right. The parentheses keep the predicate
        // from being parsed as part of the left operand.
        out.write('(');

        write_operand(&self.expr, dialect, out, self.precedence(), false)?;
        if self.negated {
            out.write_str(" NOT IN ");
        } else {
            out.write_str(" IN ");
        }
        write_operand(&self.list, dialect, out, self.precedence(), false)?;

        out.write(')');

        Ok(())
    }
}

impl super::WriteSQL for expr::Between {
    type Error = error::Error;

    #[inline]
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        // SQL Server ranks `AND` above `IN`/`BETWEEN`/`OR`, and those four share
        // a level evaluated left to right. The parentheses keep the predicate
        // from being parsed as part of the left operand.
        out.write('(');

        write_operand(&self.expr, dialect, out, self.precedence(), false)?;
        if self.negated {
            out.write_str(" NOT BETWEEN ");
        } else {
            out.write_str(" BETWEEN ");
        }
        write_operand(&self.low, dialect, out, self.precedence(), true)?;
        out.write_str(" AND ");
        write_operand(&self.high, dialect, out, self.precedence(), true)?;

        out.write(')');

        Ok(())
    }
}

impl super::WriteSQL for expr::Cast {
    type Error = error::Error;

    #[inline]
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        let paren_required = !matches!(
            &*self.expr,
            expr::ExprData::Value(..)
                | expr::ExprData::Ident(..)
                | expr::ExprData::Function(..)
                | expr::ExprData::Tuple(..)
        );

        let config = dialect.config();

        if matches!(config.cast_syntax, dialects::abc::CastSyntax::CastFunction) {
            out.write_str("CAST(");
        }

        if paren_required {
            out.write('(');
        }
        self.expr.write_sql(dialect, out)?;
        if paren_required {
            out.write(')');
        }

        match config.cast_syntax {
            dialects::abc::CastSyntax::CastFunction => out.write_str(" AS "),
            dialects::abc::CastSyntax::Shorthand => out.write_str("::"),
        }

        self.data_type_name.write_sql(dialect, out)?;
        if matches!(config.cast_syntax, dialects::abc::CastSyntax::CastFunction) {
            out.write(')');
        }

        Ok(())
    }
}

impl super::WriteSQL for expr::Trim {
    type Error = error::Error;

    #[inline]
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        let config = dialect.config();

        match config.trim_syntax {
            dialects::abc::TrimSyntax::SqlFrom => {
                out.write_str("TRIM(");

                match (&self.where_, &self.characters) {
                    (expr::TrimWhere::Both, None) => self.expr.write_sql(dialect, out)?,
                    (expr::TrimWhere::Both, Some(characters)) => {
                        characters.write_sql(dialect, out)?;
                        out.write_str(" FROM ");
                        self.expr.write_sql(dialect, out)?;
                    }
                    (side, None) => {
                        out.write_str(side.into());
                        out.write_str(" FROM ");
                        self.expr.write_sql(dialect, out)?;
                    }
                    (side, Some(characters)) => {
                        out.write_str(side.into());
                        out.write(' ');
                        characters.write_sql(dialect, out)?;
                        out.write_str(" FROM ");
                        self.expr.write_sql(dialect, out)?;
                    }
                }
                out.write(')');
                Ok(())
            }
            dialects::abc::TrimSyntax::Function { supports_characters } => {
                if !supports_characters && self.characters.is_some() {
                    return Err(error::Error::write_sql_error(
                        "Trim.characters feature is not supported by this dialect",
                    ));
                }

                let name = match self.where_ {
                    expr::TrimWhere::Both => "TRIM",
                    expr::TrimWhere::Leading => "LTRIM",
                    expr::TrimWhere::Trailing => "RTRIM",
                };
                out.write_str(name);
                out.write('(');

                self.expr.write_sql(dialect, out)?;

                if let Some(characters) = &self.characters {
                    out.write_str(", ");
                    super::WriteSQL::write_sql(characters.as_ref(), dialect, out)?;
                }
                out.write(')');
                Ok(())
            }
        }
    }
}

impl super::WriteSQL for expr::Case {
    type Error = error::Error;

    #[inline]
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        out.write_str("CASE");
        if let Some(operand) = &self.operand {
            out.write(' ');
            operand.write_sql(dialect, out)?;
        }
        for (when, then) in &self.when {
            out.write_str(" WHEN ");
            when.write_sql(dialect, out)?;
            out.write_str(" THEN ");
            then.write_sql(dialect, out)?;
        }
        if let Some(else_result) = &self.else_ {
            out.write_str(" ELSE ");
            else_result.write_sql(dialect, out)?;
        }
        out.write_str(" END");
        Ok(())
    }
}

impl super::WriteSQL for expr::Custom {
    type Error = error::Error;

    #[inline]
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        let bytes = self.sql.as_bytes();
        let mut i = 0;
        let mut start = 0;
        let mut used = 0usize;

        while i < bytes.len() {
            if bytes[i] == b'{' {
                if i + 1 < bytes.len() && bytes[i + 1] == b'{' {
                    out.write_str(&self.sql[start..i]);
                    out.write('{');
                    i += 2;
                    start = i;
                    continue;
                }
                if i + 1 < bytes.len() && bytes[i + 1] == b'}' {
                    out.write_str(&self.sql[start..i]);
                    if used >= self.args.len() {
                        return Err(error::Error::value_error(format!(
                            "invalid custom template: {} placeholders != {} arguments",
                            used + 1,
                            self.args.len()
                        )));
                    }
                    self.args[used].write_sql(dialect, out)?;
                    used += 1;
                    i += 2;
                    start = i;
                    continue;
                }
            } else if bytes[i] == b'}' && i + 1 < bytes.len() && bytes[i + 1] == b'}' {
                out.write_str(&self.sql[start..i]);
                out.write('}');
                i += 2;
                start = i;
                continue;
            }
            i += 1;
        }
        out.write_str(&self.sql[start..]);

        if used != self.args.len() {
            return Err(error::Error::value_error(format!(
                "invalid custom template: {used} placeholders != {} arguments",
                self.args.len()
            )));
        }
        Ok(())
    }
}

/// Writes a `LIKE` operand, optionally wrapped in `LOWER(...)`.
///
/// When `paren_if_equal` is `Some`, wraps the operand according to `Like`
/// precedence; when `None` (e.g. inside a comma-separated list), writes it raw.
fn write_like_operand<W: super::SQLWriter>(
    expr: &expr::Expr,
    dialect: &dialects::Dialect,
    out: &mut W,
    wrap_lower: bool,
    parent_prec: u8,
    paren_if_equal: Option<bool>,
) -> error::Result<()> {
    if wrap_lower {
        out.write_str("LOWER(");
        super::WriteSQL::write_sql(expr.as_ref(), dialect, out)?;
        out.write(')');
        Ok(())
    } else if let Some(paren_if_equal) = paren_if_equal {
        write_operand(expr, dialect, out, parent_prec, paren_if_equal)
    } else {
        super::WriteSQL::write_sql(expr.as_ref(), dialect, out)
    }
}

#[inline(always)]
fn write_escape<W: super::SQLWriter>(
    dialect: &dialects::Dialect,
    out: &mut W,
    escape: Option<char>,
) {
    if let Some(c) = escape {
        out.write_str(" ESCAPE ");
        let mut buf = [0u8; 4];
        dialect.write_string_literal(out, c.encode_utf8(&mut buf));
    }
}

impl super::WriteSQL for expr::Like {
    type Error = error::Error;

    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        let (any_syntax, check_scalar_escape) = match &self.pattern {
            expr::LikePatternKind::One(_) => (None, self.escape.is_some()),
            expr::LikePatternKind::Any(_) => {
                let any = dialect.like_any_syntax(self.escape.is_some());
                (
                    Some(any),
                    self.escape.is_some()
                        && matches!(any, dialects::abc::LikeAnySyntax::OrExpansion),
                )
            }
        };

        let (keyword, wrap_lower) =
            match dialect.like_syntax(self.case_insensitive, check_scalar_escape) {
                dialects::abc::LikeSyntax::Like => ("LIKE", false),
                dialects::abc::LikeSyntax::ILike => ("ILIKE", false),
                dialects::abc::LikeSyntax::LikeLower => ("LIKE", true),
            };

        let prec = self.precedence();

        match (&self.pattern, any_syntax) {
            // Simple syntax
            (expr::LikePatternKind::One(pattern), None) => {
                write_like_operand(&self.expr, dialect, out, wrap_lower, prec, Some(false))?;
                out.write_str(if self.negated { " NOT " } else { " " });
                out.write_str(keyword);
                out.write(' ');
                write_like_operand(pattern, dialect, out, wrap_lower, prec, Some(true))?;

                write_escape(dialect, out, self.escape);
                Ok(())
            }
            // OrExpansion syntax
            (
                expr::LikePatternKind::Any(patterns),
                Some(dialects::abc::LikeAnySyntax::OrExpansion),
            ) => {
                let sep = if self.negated { " AND " } else { " OR " };
                out.write('(');
                for (i, pattern) in patterns.iter().enumerate() {
                    if i > 0 {
                        out.write_str(sep);
                    }
                    write_like_operand(&self.expr, dialect, out, wrap_lower, prec, Some(false))?;
                    out.write_str(if self.negated { " NOT " } else { " " });
                    out.write_str(keyword);
                    out.write(' ');
                    write_like_operand(pattern, dialect, out, wrap_lower, prec, Some(true))?;
                    write_escape(dialect, out, self.escape);
                }
                out.write(')');
                Ok(())
            }
            // ArrayConstructor syntax
            (
                expr::LikePatternKind::Any(patterns),
                Some(dialects::abc::LikeAnySyntax::ArrayConstructor),
            ) => {
                if self.negated {
                    out.write_str("NOT (");
                }

                write_like_operand(&self.expr, dialect, out, wrap_lower, prec, Some(false))?;
                out.write(' ');
                out.write_str(keyword);
                out.write_str(" ANY (ARRAY[");
                for (i, pattern) in patterns.iter().enumerate() {
                    if i > 0 {
                        out.write_str(", ");
                    }
                    write_like_operand(pattern, dialect, out, wrap_lower, prec, None)?;
                }
                out.write_str("])");
                write_escape(dialect, out, self.escape);

                if self.negated {
                    out.write(')');
                }

                Ok(())
            }
            // PatternList syntax
            (
                expr::LikePatternKind::Any(patterns),
                Some(dialects::abc::LikeAnySyntax::PatternList),
            ) => {
                if self.negated {
                    out.write_str("NOT (");
                }

                write_like_operand(&self.expr, dialect, out, wrap_lower, prec, Some(false))?;
                out.write(' ');
                out.write_str(keyword);
                out.write_str(" ANY (");
                for (i, pattern) in patterns.iter().enumerate() {
                    if i > 0 {
                        out.write_str(", ");
                    }
                    write_like_operand(pattern, dialect, out, wrap_lower, prec, None)?;
                }
                out.write(')');
                write_escape(dialect, out, self.escape);

                if self.negated {
                    out.write(')');
                }

                Ok(())
            }
            _ => unreachable!(),
        }
    }
}

impl super::WriteSQL for expr::ExprData {
    type Error = error::Error;

    #[inline]
    fn write_sql<W: super::SQLWriter>(
        &self,
        dialect: &dialects::Dialect,
        out: &mut W,
    ) -> Result<(), Self::Error> {
        match self {
            Self::Ident(x) => x.write_sql(dialect, out),
            Self::Value(x) => x.write_sql(dialect, out),
            Self::Tuple(x) => x.write_sql(dialect, out),
            Self::Unary(x) => x.write_sql(dialect, out),
            Self::Binary(x) => x.write_sql(dialect, out),
            Self::Function(x) => x.write_sql(dialect, out),
            Self::IsEqual(x) => x.write_sql(dialect, out),
            Self::IsDistinctFrom(x) => x.write_sql(dialect, out),
            Self::IsIn(x) => x.write_sql(dialect, out),
            Self::Between(x) => x.write_sql(dialect, out),
            Self::Cast(x) => x.write_sql(dialect, out),
            Self::Trim(x) => x.write_sql(dialect, out),
            Self::Case(x) => x.write_sql(dialect, out),
            Self::Like(x) => x.write_sql(dialect, out),
            Self::Custom(x) => x.write_sql(dialect, out),
        }
    }
}
