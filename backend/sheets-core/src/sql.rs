//! A formula as a SQL expression over the sheet's table: [`crate::to_sql`].

use super::{ident, literal, sql_number, BinaryOp, Expr, Function, UnaryOp};

impl Expr {
    /// The expression as SQL over `table`; `aggregate` is the function a
    /// range is the argument of.
    pub(crate) fn sql(&self, table: &str, aggregate: Option<Function>) -> Result<String, String> {
        Ok(match self {
            Expr::Num(n) => sql_number(*n)?,
            Expr::Str(s) => literal(s),
            Expr::Bool(b) => if *b { "1" } else { "0" }.to_string(),
            Expr::Cell { col, row: None } => ident(col)?,
            Expr::Cell {
                col,
                row: Some(row),
            } => format!(
                "(SELECT {} FROM {} WHERE \"_row\" = {} LIMIT 1)",
                ident(col)?,
                table,
                row
            ),
            Expr::Range { .. } => {
                let function = aggregate
                    .ok_or_else(|| "a range needs SUM, AVG, MIN, MAX or COUNT".to_string())?;
                if !function.is_aggregate() {
                    return Err("a range needs an aggregate function".to_string());
                }
                self.range_sql(table, function)?
            }
            Expr::Unary(op, inner) => {
                let inner = inner.sql(table, None)?;
                match op {
                    UnaryOp::Neg => format!("(-{inner})"),
                    UnaryOp::Pos => inner,
                    UnaryOp::Not => format!("(NOT {inner})"),
                }
            }
            Expr::Binary(op, left, right) => {
                let left = left.sql(table, None)?;
                let right = right.sql(table, None)?;
                let symbol = match op {
                    BinaryOp::Add => "+",
                    BinaryOp::Sub => "-",
                    BinaryOp::Mul => "*",
                    BinaryOp::Div => "/",
                    BinaryOp::Mod => "%",
                    BinaryOp::Pow => return Ok(format!("POWER({left}, {right})")),
                    BinaryOp::Concat => "||",
                    BinaryOp::Eq => "=",
                    BinaryOp::Ne => "<>",
                    BinaryOp::Lt => "<",
                    BinaryOp::Le => "<=",
                    BinaryOp::Gt => ">",
                    BinaryOp::Ge => ">=",
                    BinaryOp::And => "AND",
                    BinaryOp::Or => "OR",
                };
                format!("({left} {symbol} {right})")
            }
            Expr::Call(function, args) => return Expr::call_sql(*function, args, table),
        })
    }

    fn call_sql(function: Function, args: &[Expr], table: &str) -> Result<String, String> {
        if function == Function::If {
            if args.len() != 3 {
                return Err("IF takes three arguments".to_string());
            }
            return Ok(format!(
                "CASE WHEN {} THEN {} ELSE {} END",
                args[0].sql(table, None)?,
                args[1].sql(table, None)?,
                args[2].sql(table, None)?
            ));
        }
        // An aggregate over a whole range is one SQL statement, not a
        // subquery of a subquery.
        if function.is_aggregate() && args.len() == 1 {
            if let Expr::Range { .. } = &args[0] {
                return args[0].range_sql(table, function);
            }
        }
        let parts = args
            .iter()
            .map(|arg| arg.sql(table, None))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(format!("{}({})", function.name(), parts.join(", ")))
    }

    fn range_sql(&self, table: &str, function: Function) -> Result<String, String> {
        let Expr::Range { col, from, to } = self else {
            return Err("not a range".to_string());
        };
        Ok(format!(
            "(SELECT {}({}) FROM {} WHERE \"_row\" BETWEEN {} AND {})",
            function.name(),
            ident(col)?,
            table,
            from,
            to
        ))
    }
}
