//! A formula run over a row of values and the sheet's other rows:
//! [`crate::evaluate`], in the service and in the browser alike.

use super::{column, eq, json_number, num, text, truth, value, BinaryOp, Expr, Function, UnaryOp};
use serde_json::Value;
use std::cmp::Ordering;

impl Expr {
    /// The value of the expression for `row`, with `rows` for references
    /// to other rows.
    pub(crate) fn eval(&self, row: &Value, rows: &Value) -> Result<Value, String> {
        Ok(match self {
            Expr::Num(n) => serde_json::Number::from_f64(*n).map_or(Value::Null, Value::Number),
            Expr::Str(s) => Value::String(s.clone()),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::Cell { col, row: at } => match at {
                Some(at) => value(col, *at, rows),
                None => column(row, col).unwrap_or(Value::Null),
            },
            Expr::Range { .. } => {
                return Err("a range needs SUM, AVG, MIN, MAX or COUNT".to_string())
            }
            Expr::Unary(op, inner) => {
                let operand = inner.eval(row, rows)?;
                match op {
                    UnaryOp::Neg => Value::Number(
                        serde_json::Number::from_f64(-num(&operand))
                            .unwrap_or_else(|| serde_json::Number::from(0)),
                    ),
                    UnaryOp::Pos => operand,
                    UnaryOp::Not => Value::Bool(!truth(&operand)),
                }
            }
            Expr::Binary(op, left, right) => return Expr::eval_binary(*op, left, right, row, rows),
            Expr::Call(function, args) => return Expr::eval_call(*function, args, row, rows),
        })
    }

    fn eval_binary(
        op: BinaryOp,
        left: &Expr,
        right: &Expr,
        row: &Value,
        rows: &Value,
    ) -> Result<Value, String> {
        if op == BinaryOp::And {
            return Ok(Value::Bool(
                truth(&left.eval(row, rows)?) && truth(&right.eval(row, rows)?),
            ));
        }
        if op == BinaryOp::Or {
            return Ok(Value::Bool(
                truth(&left.eval(row, rows)?) || truth(&right.eval(row, rows)?),
            ));
        }
        let lhs = left.eval(row, rows)?;
        let rhs = right.eval(row, rows)?;
        let (lnum, rnum) = (num(&lhs), num(&rhs));
        Ok(match op {
            BinaryOp::Add => json_number(lnum + rnum),
            BinaryOp::Sub => json_number(lnum - rnum),
            BinaryOp::Mul => json_number(lnum * rnum),
            BinaryOp::Div => json_number(lnum / rnum),
            BinaryOp::Mod => json_number(lnum % rnum),
            BinaryOp::Pow => json_number(lnum.powf(rnum)),
            BinaryOp::Concat => Value::String(format!("{}{}", text(&lhs), text(&rhs))),
            BinaryOp::Eq => Value::Bool(eq(&lhs, &rhs)),
            BinaryOp::Ne => Value::Bool(!eq(&lhs, &rhs)),
            BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge
            | BinaryOp::And
            | BinaryOp::Or => {
                let ord = match (&lhs, &rhs) {
                    (Value::String(a), Value::String(b)) => a.partial_cmp(b),
                    _ => lnum.partial_cmp(&rnum),
                };
                Value::Bool(match op {
                    BinaryOp::Lt => ord == Some(Ordering::Less),
                    BinaryOp::Le => matches!(ord, Some(Ordering::Less | Ordering::Equal)),
                    BinaryOp::Gt => ord == Some(Ordering::Greater),
                    BinaryOp::Ge => matches!(ord, Some(Ordering::Greater | Ordering::Equal)),
                    _ => false,
                })
            }
        })
    }

    fn eval_call(
        function: Function,
        args: &[Expr],
        row: &Value,
        rows: &Value,
    ) -> Result<Value, String> {
        if function == Function::If {
            return if truth(&args[0].eval(row, rows)?) {
                args[1].eval(row, rows)
            } else {
                args[2].eval(row, rows)
            };
        }
        if function.is_aggregate() && args.len() == 1 {
            if let Expr::Range { .. } = &args[0] {
                return args[0].range_eval(rows, function);
            }
        }
        let vals = args
            .iter()
            .map(|arg| arg.eval(row, rows))
            .collect::<Result<Vec<_>, _>>()?;
        let first = || num(&vals[0]);
        Ok(match function {
            Function::Sum => json_number(vals.iter().map(num).sum()),
            Function::Avg => {
                json_number(vals.iter().map(num).sum::<f64>() / Expr::count(vals.len()))
            }
            Function::Min => json_number(vals.iter().map(num).fold(f64::INFINITY, f64::min)),
            Function::Max => json_number(vals.iter().map(num).fold(f64::NEG_INFINITY, f64::max)),
            Function::Count => json_number(Expr::count(vals.len())),
            Function::Abs => json_number(first().abs()),
            Function::Round => {
                let digits = Expr::round_digits(num(vals.get(1).unwrap_or(&Value::Null)));
                let scale = 10f64.powi(digits);
                json_number((first() * scale).round() / scale)
            }
            Function::Power => json_number(first().powf(num(&vals[1]))),
            Function::Len => {
                Value::Number(serde_json::Number::from(text(&vals[0]).chars().count()))
            }
            Function::Upper => Value::String(text(&vals[0]).to_uppercase()),
            Function::Lower => Value::String(text(&vals[0]).to_lowercase()),
            Function::Coalesce => vals
                .into_iter()
                .find(|val| !matches!(val, Value::Null))
                .unwrap_or(Value::Null),
            Function::If => Value::Null,
        })
    }

    /// How many values there are, as a number to divide by.
    fn count(len: usize) -> f64 {
        f64::from(u32::try_from(len).unwrap_or(u32::MAX))
    }

    /// `ROUND`'s digits: toward zero, `NaN` as 0, and past ±400 (where ten
    /// to the power is already infinite or zero) held there.
    fn round_digits(digits: f64) -> i32 {
        let whole = digits.trunc();
        (-400..=400)
            .find(|candidate| f64::from(*candidate).total_cmp(&whole).is_eq())
            .unwrap_or(if whole > 0.0 {
                400
            } else if whole < 0.0 {
                -400
            } else {
                0
            })
    }

    /// An aggregate over a range of rows: `SUM(A2:A9)`.
    fn range_eval(&self, rows: &Value, function: Function) -> Result<Value, String> {
        let Expr::Range { col, from, to } = self else {
            return Err("not a range".to_string());
        };
        let numbers = rows
            .as_array()
            .into_iter()
            .flatten()
            .filter(|candidate| {
                candidate
                    .get("_row")
                    .and_then(Value::as_u64)
                    .is_some_and(|at| at >= *from as u64 && at <= *to as u64)
            })
            .filter_map(|candidate| column(candidate, col))
            .filter(|val| !matches!(val, Value::Null))
            .map(|val| num(&val))
            .collect::<Vec<_>>();
        let total = || numbers.iter().sum::<f64>();
        let result = match function {
            // An empty f64 sum is -0.0; adding 0.0 makes it a plain zero.
            Function::Sum => Some(0.0 + total()),
            Function::Avg => (!numbers.is_empty()).then(|| total() / Expr::count(numbers.len())),
            Function::Min => {
                (!numbers.is_empty()).then(|| numbers.iter().copied().fold(f64::INFINITY, f64::min))
            }
            Function::Max => (!numbers.is_empty())
                .then(|| numbers.iter().copied().fold(f64::NEG_INFINITY, f64::max)),
            Function::Count => Some(Expr::count(numbers.len())),
            _ => return Err("a range needs SUM, AVG, MIN, MAX or COUNT".to_string()),
        };
        Ok(result.map_or(Value::Null, json_number))
    }
}
