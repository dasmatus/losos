//! The formula grammar of LosOS Sheets.
//!
//! A formula is a small expression language, not arbitrary SQL or JavaScript.
//! It is parsed once here and used two ways: [`to_sql`] turns it into a SQLite
//! / libSQL expression over the sheet's real table, and [`evaluate`] runs the
//! same tree over a row of values (in the service, or in WebAssembly in the
//! client). Only the functions and operators listed in [`Function`] exist, so
//! an imported spreadsheet cannot turn a cell into a statement.
//!
//! Cell references are `A1`, `B2`: the column names the sheet gives its
//! fields and the row's `_row`. A reference to the current row becomes a
//! plain column; one to another row becomes a read-only scalar subquery.
//! A range `A2:A9` is only legal as the argument of an aggregate.

mod eval;
mod lex;
mod sql;
#[cfg(feature = "wasm")]
pub mod wasm;

use lex::Tok;
use serde_json::Value;

/// A parsed formula. Kept public so the two backends share one tree.
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Num(f64),
    Str(String),
    Bool(bool),
    Cell { col: String, row: Option<usize> },
    Range { col: String, from: usize, to: usize },
    Unary(UnaryOp, Box<Expr>),
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    Call(Function, Vec<Expr>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Pos,
    Not,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    Concat,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

/// The only functions a formula may call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Function {
    Sum,
    Avg,
    Min,
    Max,
    Count,
    Abs,
    Round,
    Power,
    Len,
    Upper,
    Lower,
    Coalesce,
    If,
}

impl Function {
    fn parse(name: &str) -> Option<Self> {
        match name.to_ascii_uppercase().as_str() {
            "SUM" => Some(Self::Sum),
            "AVG" | "AVERAGE" => Some(Self::Avg),
            "MIN" => Some(Self::Min),
            "MAX" => Some(Self::Max),
            "COUNT" => Some(Self::Count),
            "ABS" => Some(Self::Abs),
            "ROUND" => Some(Self::Round),
            "POWER" => Some(Self::Power),
            "LEN" | "LENGTH" => Some(Self::Len),
            "UPPER" => Some(Self::Upper),
            "LOWER" => Some(Self::Lower),
            "COALESCE" => Some(Self::Coalesce),
            "IF" => Some(Self::If),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Sum => "SUM",
            Self::Avg => "AVG",
            Self::Min => "MIN",
            Self::Max => "MAX",
            Self::Count => "COUNT",
            Self::Abs => "ABS",
            Self::Round => "ROUND",
            Self::Power => "POWER",
            Self::Len => "LENGTH",
            Self::Upper => "UPPER",
            Self::Lower => "LOWER",
            Self::Coalesce => "COALESCE",
            Self::If => "IF",
        }
    }

    fn arity(self) -> (usize, usize) {
        match self {
            Self::If => (3, 3),
            Self::Coalesce => (2, 8),
            Self::Round | Self::Power => (2, 2),
            _ => (1, 1),
        }
    }

    fn is_aggregate(self) -> bool {
        matches!(
            self,
            Self::Sum | Self::Avg | Self::Min | Self::Max | Self::Count
        )
    }
}

/// Reads a formula. A leading `=` is optional.
///
/// # Errors
/// Why the text is not a formula.
pub fn parse(source: &str) -> Result<Expr, String> {
    let source = source.strip_prefix('=').unwrap_or(source).trim();
    if source.is_empty() {
        return Err("empty formula".to_string());
    }
    let toks = Tok::lex(source)?;
    let mut p = Parser {
        toks,
        at: 0,
        depth: 0,
        operations: 0,
    };
    let expr = p.or_expr()?;
    if p.at != p.toks.len() {
        return Err(format!(
            "unexpected {:?} at character {}",
            p.toks[p.at], p.at
        ));
    }
    Ok(expr)
}

// Bound nesting so recursion cannot overflow the stack.
const MAX_DEPTH: usize = 64;

// Bounds the height of the tree, so evaluating, compiling and dropping it
// cannot overflow the stack.
const MAX_OPERATIONS: usize = 256;

struct Parser {
    toks: Vec<Tok>,
    at: usize,
    depth: usize,
    operations: usize,
}

impl Parser {
    fn enter(&mut self) -> Result<(), String> {
        if self.depth >= MAX_DEPTH {
            return Err("formula is nested too deeply".to_string());
        }
        self.depth += 1;
        Ok(())
    }

    fn leave(&mut self) {
        self.depth -= 1;
    }

    fn node(&mut self) -> Result<(), String> {
        if self.operations >= MAX_OPERATIONS {
            return Err("formula has too many operations".to_string());
        }
        self.operations += 1;
        Ok(())
    }

    fn eat_op(&mut self, op: &str) -> bool {
        if matches!(self.toks.get(self.at), Some(Tok::Op(o)) if *o == op) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn eat_keyword(&mut self, keyword: &str) -> bool {
        if matches!(self.toks.get(self.at), Some(Tok::Ident(s)) if s.eq_ignore_ascii_case(keyword))
        {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn or_expr(&mut self) -> Result<Expr, String> {
        let mut left = self.and_expr()?;
        while self.eat_keyword("OR") {
            let right = self.and_expr()?;
            self.node()?;
            left = Expr::Binary(BinaryOp::Or, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn and_expr(&mut self) -> Result<Expr, String> {
        let mut left = self.comparison()?;
        while self.eat_keyword("AND") {
            let right = self.comparison()?;
            self.node()?;
            left = Expr::Binary(BinaryOp::And, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn comparison(&mut self) -> Result<Expr, String> {
        let mut left = self.concat()?;
        loop {
            let op = match self.toks.get(self.at) {
                Some(Tok::Op("=")) => BinaryOp::Eq,
                Some(Tok::Op("!=" | "<>")) => BinaryOp::Ne,
                Some(Tok::Op("<")) => BinaryOp::Lt,
                Some(Tok::Op("<=")) => BinaryOp::Le,
                Some(Tok::Op(">")) => BinaryOp::Gt,
                Some(Tok::Op(">=")) => BinaryOp::Ge,
                _ => break,
            };
            self.at += 1;
            let right = self.concat()?;
            self.node()?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn concat(&mut self) -> Result<Expr, String> {
        let mut left = self.add()?;
        while self.eat_op("&") {
            let right = self.add()?;
            self.node()?;
            left = Expr::Binary(BinaryOp::Concat, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn add(&mut self) -> Result<Expr, String> {
        let mut left = self.mul()?;
        loop {
            let op = if self.eat_op("+") {
                BinaryOp::Add
            } else if self.eat_op("-") {
                BinaryOp::Sub
            } else {
                break;
            };
            let right = self.mul()?;
            self.node()?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn mul(&mut self) -> Result<Expr, String> {
        let mut left = self.power()?;
        loop {
            let op = if self.eat_op("*") {
                BinaryOp::Mul
            } else if self.eat_op("/") {
                BinaryOp::Div
            } else if self.eat_op("%") {
                BinaryOp::Mod
            } else {
                break;
            };
            let right = self.power()?;
            self.node()?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn power(&mut self) -> Result<Expr, String> {
        let left = self.unary()?;
        if self.eat_op("^") {
            self.enter()?;
            let right = self.power();
            self.leave();
            let right = right?;
            self.node()?;
            Ok(Expr::Binary(BinaryOp::Pow, Box::new(left), Box::new(right)))
        } else {
            Ok(left)
        }
    }

    fn unary(&mut self) -> Result<Expr, String> {
        let op = if self.eat_op("-") {
            Some(UnaryOp::Neg)
        } else if self.eat_op("+") {
            Some(UnaryOp::Pos)
        } else if matches!(self.toks.get(self.at), Some(Tok::Ident(s)) if s.eq_ignore_ascii_case("NOT"))
        {
            self.at += 1;
            Some(UnaryOp::Not)
        } else {
            None
        };
        if let Some(op) = op {
            self.enter()?;
            let inner = self.unary();
            self.leave();
            let inner = inner?;
            self.node()?;
            Ok(Expr::Unary(op, Box::new(inner)))
        } else {
            self.primary()
        }
    }

    fn primary(&mut self) -> Result<Expr, String> {
        match self.toks.get(self.at).cloned() {
            Some(Tok::Num(n)) => {
                self.at += 1;
                let value = n.parse::<f64>().map_err(|_| format!("bad number {n}"))?;
                if !value.is_finite() {
                    return Err("numbers must be finite".to_string());
                }
                Ok(Expr::Num(value))
            }
            Some(Tok::Str(s)) => {
                self.at += 1;
                Ok(Expr::Str(s))
            }
            Some(Tok::Open) => {
                self.at += 1;
                self.enter()?;
                let e = self.or_expr();
                self.leave();
                let e = e?;
                match self.toks.get(self.at) {
                    Some(Tok::Close) => {
                        self.at += 1;
                        Ok(e)
                    }
                    _ => Err("missing )".to_string()),
                }
            }
            Some(Tok::Ident(name)) => {
                if name.eq_ignore_ascii_case("AND") || name.eq_ignore_ascii_case("OR") {
                    return Err(format!("unexpected {name}"));
                }
                self.at += 1;
                if matches!(self.toks.get(self.at), Some(Tok::Open)) {
                    self.at += 1;
                    let mut args = Vec::new();
                    if !matches!(self.toks.get(self.at), Some(Tok::Close)) {
                        loop {
                            self.enter()?;
                            let arg = self.or_expr();
                            self.leave();
                            args.push(arg?);
                            if matches!(self.toks.get(self.at), Some(Tok::Comma)) {
                                self.at += 1;
                            } else {
                                break;
                            }
                        }
                    }
                    if !matches!(self.toks.get(self.at), Some(Tok::Close)) {
                        return Err("missing )".to_string());
                    }
                    self.at += 1;
                    let f =
                        Function::parse(&name).ok_or_else(|| format!("unknown function {name}"))?;
                    let (min, max) = f.arity();
                    if args.len() < min || args.len() > max {
                        return Err(format!("{name} takes {min} to {max} arguments"));
                    }
                    self.node()?;
                    Ok(Expr::Call(f, args))
                } else if name.eq_ignore_ascii_case("TRUE") {
                    Ok(Expr::Bool(true))
                } else if name.eq_ignore_ascii_case("FALSE") {
                    Ok(Expr::Bool(false))
                } else {
                    let (col, row) = split_ref(&name)?;
                    if matches!(self.toks.get(self.at), Some(Tok::Colon)) {
                        self.at += 1;
                        match self.toks.get(self.at).cloned() {
                            Some(Tok::Ident(end)) => {
                                self.at += 1;
                                let (end_col, end_row) = split_ref(&end)?;
                                let (Some(from), Some(to)) = (row, end_row) else {
                                    return Err(
                                        "a range needs two cell references, like A2:A9".to_string()
                                    );
                                };
                                if end_col != col || to < from {
                                    return Err("a range must run down one column".to_string());
                                }
                                Ok(Expr::Range { col, from, to })
                            }
                            _ => Err("missing range end".to_string()),
                        }
                    } else {
                        Ok(Expr::Cell { col, row })
                    }
                }
            }
            _ => Err("expected a value".to_string()),
        }
    }
}

/// `B7` is a reference to column B in row 7; `price` is the same column in
/// the current row. Bare identifiers stay usable because a sheet's fields
/// have names people chose, not only spreadsheet letters.
fn split_ref(name: &str) -> Result<(String, Option<usize>), String> {
    if name.is_empty()
        || !name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
    {
        return Err(format!("bad name {name}"));
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(format!("bad name {name}"));
    }
    let digits = name.trim_start_matches(|c: char| c.is_ascii_alphabetic() || c == '_');
    if digits.is_empty() {
        return Ok((name.to_string(), None));
    }
    if !digits.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!("bad cell reference {name}"));
    }
    let row = digits
        .parse::<usize>()
        .map_err(|_| "row too large".to_string())?;
    let col = &name[..name.len() - digits.len()];
    if row == 0 {
        return Err("rows start at 1".to_string());
    }
    Ok((col.to_string(), Some(row)))
}

fn ident(name: &str) -> Result<String, String> {
    if name.is_empty()
        || !name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err(format!("unsafe identifier {name}"));
    }
    Ok(format!("\"{name}\""))
}

fn literal(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

fn sql_number(n: f64) -> Result<String, String> {
    if !n.is_finite() {
        return Err("numbers must be finite".to_string());
    }
    Ok(n.to_string())
}

/// Turns a formula into a SQL expression over `table`. Only numbers, quoted
/// strings and checked identifiers come from user text: no statement,
/// comment or semicolon can be smuggled in.
/// # Errors
/// A bad table name, or why the text is not a formula.
pub fn to_sql(source: &str, table: &str) -> Result<String, String> {
    let t = ident(table)?;
    parse(source)?.sql(&t, None)
}

/// Evaluates a parsed formula with the values of one row, and optionally a
/// table of other rows (for references to a row other than the current one).
/// Both inputs are JSON objects; the result is a JSON value as text.
/// # Errors
/// Bad JSON in, or why the text is not a formula that runs.
pub fn evaluate(source: &str, row: &str, table: &str) -> Result<String, String> {
    let expr = parse(source)?;
    let row: Value = serde_json::from_str(row).map_err(|e| format!("bad row: {e}"))?;
    let rows: Value = serde_json::from_str(table).map_err(|e| format!("bad table: {e}"))?;
    if !row.is_object() || !rows.is_array() {
        return Err("row must be an object and table an array".to_string());
    }
    let v = expr.eval(&row, &rows)?;
    serde_json::to_string(&v).map_err(|e| e.to_string())
}

fn value(col: &str, row: usize, rows: &Value) -> Value {
    rows.as_array()
        .and_then(|a| {
            a.iter().find(|r| {
                r.get("_row")
                    .and_then(Value::as_u64)
                    .is_some_and(|n| n == row as u64)
            })
        })
        .and_then(|r| column(r, col))
        .unwrap_or(Value::Null)
}

fn column(row: &Value, col: &str) -> Option<Value> {
    row.get(col)
        .or_else(|| {
            row.as_object().and_then(|o| {
                o.iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case(col))
                    .map(|(_, v)| v)
            })
        })
        .cloned()
}

fn num(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(0.0),
        Value::String(s) => s.parse().unwrap_or(0.0),
        Value::Bool(b) if *b => 1.0,
        _ => 0.0,
    }
}

fn truth(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|n| n != 0.0),
        Value::String(s) => !s.is_empty() && s != "0" && !s.eq_ignore_ascii_case("false"),
        _ => false,
    }
}

fn eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Null, Value::Null) => true,
        (Value::String(s), Value::String(t)) => s == t,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (
            Value::Number(_) | Value::String(_) | Value::Bool(_),
            Value::Number(_) | Value::String(_) | Value::Bool(_),
        ) => num(a) == num(b),
        _ => false,
    }
}

fn json_number(n: f64) -> Value {
    if !n.is_finite() {
        return Value::Null;
    }
    serde_json::Number::from_f64(n).map_or(Value::Null, Value::Number)
}

fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

/// The parsed tree as JSON, for the editor's formula hints and tests.
///
/// # Errors
/// Why the text is not a formula.
pub fn tree_json(source: &str) -> Result<String, String> {
    fn json(e: &Expr) -> Value {
        match e {
            Expr::Num(n) => serde_json::json!({ "kind": "number", "value": n }),
            Expr::Str(s) => serde_json::json!({ "kind": "text", "value": s }),
            Expr::Bool(b) => serde_json::json!({ "kind": "bool", "value": b }),
            Expr::Cell { col, row } => {
                serde_json::json!({ "kind": "cell", "column": col, "row": row })
            }
            Expr::Range { col, from, to } => {
                serde_json::json!({ "kind": "range", "column": col, "from": from, "to": to })
            }
            Expr::Unary(op, e) => {
                serde_json::json!({ "kind": "unary", "op": format!("{op:?}"), "expr": json(e) })
            }
            Expr::Binary(op, a, b) => {
                serde_json::json!({ "kind": "binary", "op": format!("{op:?}"), "left": json(a), "right": json(b) })
            }
            Expr::Call(f, args) => serde_json::json!({
                "kind": "call", "function": f.name(),
                "args": args.iter().map(json).collect::<Vec<_>>(),
            }),
        }
    }
    serde_json::to_string(&json(&parse(source)?)).map_err(|e| e.to_string())
}
