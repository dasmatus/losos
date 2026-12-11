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

#[cfg(feature = "wasm")]
mod wasm;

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
pub fn parse(source: &str) -> Result<Expr, String> {
    let source = source.strip_prefix('=').unwrap_or(source).trim();
    if source.is_empty() {
        return Err("empty formula".to_string());
    }
    let toks = lex(source)?;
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

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(String),
    Ident(String),
    Str(String),
    Op(&'static str),
    Open,
    Close,
    Comma,
    Colon,
}

fn lex(src: &str) -> Result<Vec<Tok>, String> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            c if c.is_ascii_whitespace() => i += 1,
            c if c.is_ascii_digit() || c == b'.' => {
                let start = i;
                let mut dot = c == b'.';
                i += 1;
                while i < b.len() && (b[i].is_ascii_digit() || (b[i] == b'.' && !dot)) {
                    dot |= b[i] == b'.';
                    i += 1;
                }
                out.push(Tok::Num(src[start..i].to_string()));
            }
            c if c.is_ascii_alphabetic() || c == b'_' => {
                let start = i;
                i += 1;
                while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'.')
                {
                    i += 1;
                }
                out.push(Tok::Ident(src[start..i].to_string()));
            }
            b'"' | b'\'' => {
                let quote = b[i];
                i += 1;
                let start = i;
                while i < b.len() && b[i] != quote {
                    i += 1;
                }
                if i >= b.len() {
                    return Err("unterminated string".to_string());
                }
                out.push(Tok::Str(src[start..i].to_string()));
                i += 1;
            }
            b'(' => {
                out.push(Tok::Open);
                i += 1;
            }
            b')' => {
                out.push(Tok::Close);
                i += 1;
            }
            b',' | b';' => {
                out.push(Tok::Comma);
                i += 1;
            }
            b':' => {
                out.push(Tok::Colon);
                i += 1;
            }
            _ => {
                let op = match b[i] {
                    b'>' if b.get(i + 1) == Some(&b'=') => {
                        i += 2;
                        ">="
                    }
                    b'<' if b.get(i + 1) == Some(&b'=') => {
                        i += 2;
                        "<="
                    }
                    b'<' if b.get(i + 1) == Some(&b'>') => {
                        i += 2;
                        "<>"
                    }
                    b'!' if b.get(i + 1) == Some(&b'=') => {
                        i += 2;
                        "!="
                    }
                    b'+' => {
                        i += 1;
                        "+"
                    }
                    b'-' => {
                        i += 1;
                        "-"
                    }
                    b'*' => {
                        i += 1;
                        "*"
                    }
                    b'/' => {
                        i += 1;
                        "/"
                    }
                    b'%' => {
                        i += 1;
                        "%"
                    }
                    b'^' => {
                        i += 1;
                        "^"
                    }
                    b'&' => {
                        i += 1;
                        "&"
                    }
                    b'=' => {
                        i += 1;
                        "="
                    }
                    b'>' => {
                        i += 1;
                        ">"
                    }
                    b'<' => {
                        i += 1;
                        "<"
                    }
                    _ => return Err(format!("unexpected character {:?}", b[i] as char)),
                };
                out.push(Tok::Op(op));
            }
        }
    }
    Ok(out)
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
                Some(Tok::Op("!=")) | Some(Tok::Op("<>")) => BinaryOp::Ne,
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

/// Turns a formula into a SQL expression over `table`. Nothing in the
/// result comes from user text except numbers, quoted strings and validated
/// identifiers; no statement, comment or semicolon can be smuggled in.
pub fn to_sql(source: &str, table: &str) -> Result<String, String> {
    let t = ident(table)?;
    sql(&parse(source)?, &t, None)
}

fn sql(e: &Expr, table: &str, aggregate: Option<Function>) -> Result<String, String> {
    Ok(match e {
        Expr::Num(n) => sql_number(*n)?,
        Expr::Str(s) => literal(s),
        Expr::Bool(b) => if *b { "1" } else { "0" }.to_string(),
        Expr::Cell { col, row: None } => ident(col)?,
        Expr::Cell {
            col,
            row: Some(row),
        } => {
            format!(
                "(SELECT {} FROM {} WHERE \"_row\" = {} LIMIT 1)",
                ident(col)?,
                table,
                row
            )
        }
        Expr::Range { .. } => {
            let f =
                aggregate.ok_or_else(|| "a range needs SUM, AVG, MIN, MAX or COUNT".to_string())?;
            if !f.is_aggregate() {
                return Err("a range needs an aggregate function".to_string());
            }
            range_sql(e, table, f)?
        }
        Expr::Unary(op, e) => {
            let inner = sql(e, table, None)?;
            match op {
                UnaryOp::Neg => format!("(-{inner})"),
                UnaryOp::Pos => inner,
                UnaryOp::Not => format!("(NOT {inner})"),
            }
        }
        Expr::Binary(op, a, b) => {
            let left = sql(a, table, None)?;
            let right = sql(b, table, None)?;
            let symbol = match op {
                BinaryOp::Add => "+",
                BinaryOp::Sub => "-",
                BinaryOp::Mul => "*",
                BinaryOp::Div => "/",
                BinaryOp::Mod => "%",
                BinaryOp::Pow => {
                    return Ok(format!("POWER({left}, {right})"));
                }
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
        Expr::Call(f, args) => {
            if *f == Function::If {
                if args.len() != 3 {
                    return Err("IF takes three arguments".to_string());
                }
                return Ok(format!(
                    "CASE WHEN {} THEN {} ELSE {} END",
                    sql(&args[0], table, None)?,
                    sql(&args[1], table, None)?,
                    sql(&args[2], table, None)?
                ));
            }
            // An aggregate over a whole range is one SQL statement,
            // not a subquery of a subquery.
            if f.is_aggregate() && args.len() == 1 {
                if let Expr::Range { .. } = &args[0] {
                    return range_sql(&args[0], table, *f);
                }
            }
            let parts = args
                .iter()
                .map(|a| sql(a, table, None))
                .collect::<Result<Vec<_>, _>>()?;
            format!("{}({})", f.name(), parts.join(", "))
        }
    })
}

fn range_sql(e: &Expr, table: &str, f: Function) -> Result<String, String> {
    let Expr::Range { col, from, to } = e else {
        return Err("not a range".to_string());
    };
    Ok(format!(
        "(SELECT {}({}) FROM {} WHERE \"_row\" BETWEEN {} AND {})",
        f.name(),
        ident(col)?,
        table,
        from,
        to
    ))
}

/// Evaluates a parsed formula with the values of one row, and optionally a
/// table of other rows (for references to a row other than the current one).
/// Both inputs are JSON objects; the result is a JSON value as text.
pub fn evaluate(source: &str, row: &str, table: &str) -> Result<String, String> {
    let expr = parse(source)?;
    let row: Value = serde_json::from_str(row).map_err(|e| format!("bad row: {e}"))?;
    let rows: Value = serde_json::from_str(table).map_err(|e| format!("bad table: {e}"))?;
    if !row.is_object() || !rows.is_array() {
        return Err("row must be an object and table an array".to_string());
    }
    let v = eval(&expr, &row, &rows)?;
    serde_json::to_string(&v).map_err(|e| e.to_string())
}

fn value(col: &str, row: &usize, rows: &Value) -> Value {
    rows.as_array()
        .and_then(|a| {
            a.iter().find(|r| {
                r.get("_row")
                    .and_then(Value::as_u64)
                    .is_some_and(|n| n == *row as u64)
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
        Value::Bool(_) => 0.0,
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

fn eval(e: &Expr, row: &Value, rows: &Value) -> Result<Value, String> {
    Ok(match e {
        Expr::Num(n) => serde_json::Number::from_f64(*n)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        Expr::Str(s) => Value::String(s.clone()),
        Expr::Bool(b) => Value::Bool(*b),
        Expr::Cell { col, row: at } => match at {
            Some(at) => value(col, at, rows),
            None => column(row, col).unwrap_or(Value::Null),
        },
        Expr::Range { .. } => return Err("a range needs SUM, AVG, MIN, MAX or COUNT".to_string()),
        Expr::Unary(op, e) => {
            let v = eval(e, row, rows)?;
            match op {
                UnaryOp::Neg => Value::Number(
                    serde_json::Number::from_f64(-num(&v))
                        .unwrap_or_else(|| serde_json::Number::from(0)),
                ),
                UnaryOp::Pos => v,
                UnaryOp::Not => Value::Bool(!truth(&v)),
            }
        }
        Expr::Binary(op, a, b) => {
            if *op == BinaryOp::And {
                return Ok(Value::Bool(
                    truth(&eval(a, row, rows)?) && truth(&eval(b, row, rows)?),
                ));
            }
            if *op == BinaryOp::Or {
                return Ok(Value::Bool(
                    truth(&eval(a, row, rows)?) || truth(&eval(b, row, rows)?),
                ));
            }
            let x = eval(a, row, rows)?;
            let y = eval(b, row, rows)?;
            match op {
                BinaryOp::Add
                | BinaryOp::Sub
                | BinaryOp::Mul
                | BinaryOp::Div
                | BinaryOp::Mod
                | BinaryOp::Pow => {
                    let (a, b) = (num(&x), num(&y));
                    let n = match op {
                        BinaryOp::Add => a + b,
                        BinaryOp::Sub => a - b,
                        BinaryOp::Mul => a * b,
                        BinaryOp::Div => a / b,
                        BinaryOp::Mod => a % b,
                        BinaryOp::Pow => a.powf(b),
                        _ => unreachable!(),
                    };
                    serde_json::Number::from_f64(n)
                        .map(Value::Number)
                        .unwrap_or(Value::Null)
                }
                BinaryOp::Concat => {
                    fn text(v: &Value) -> String {
                        match v {
                            Value::String(s) => s.clone(),
                            Value::Null => String::new(),
                            Value::Number(n) => n.to_string(),
                            Value::Bool(b) => b.to_string(),
                            _ => String::new(),
                        }
                    }
                    Value::String(format!("{}{}", text(&x), text(&y)))
                }
                BinaryOp::Eq => Value::Bool(eq(&x, &y)),
                BinaryOp::Ne => Value::Bool(!eq(&x, &y)),
                BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
                    let ord = match (&x, &y) {
                        (Value::String(a), Value::String(b)) => a.partial_cmp(b),
                        _ => num(&x).partial_cmp(&num(&y)),
                    };
                    Value::Bool(match op {
                        BinaryOp::Lt => ord == Some(std::cmp::Ordering::Less),
                        BinaryOp::Le => matches!(
                            ord,
                            Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
                        ),
                        BinaryOp::Gt => ord == Some(std::cmp::Ordering::Greater),
                        BinaryOp::Ge => matches!(
                            ord,
                            Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
                        ),
                        _ => false,
                    })
                }
                BinaryOp::And | BinaryOp::Or => unreachable!(),
            }
        }
        Expr::Call(f, args) => {
            if *f == Function::If {
                return if truth(&eval(&args[0], row, rows)?) {
                    eval(&args[1], row, rows)
                } else {
                    eval(&args[2], row, rows)
                };
            }
            if f.is_aggregate() && args.len() == 1 {
                if let Expr::Range { .. } = &args[0] {
                    return range_eval(&args[0], rows, *f);
                }
            }
            let vals = args
                .iter()
                .map(|a| eval(a, row, rows))
                .collect::<Result<Vec<_>, _>>()?;
            match f {
                Function::Sum | Function::Avg | Function::Min | Function::Max | Function::Count => {
                    let numbers = vals.iter().map(num).collect::<Vec<_>>();
                    let n = match f {
                        Function::Sum => numbers.iter().sum(),
                        Function::Avg => numbers.iter().sum::<f64>() / numbers.len() as f64,
                        Function::Min => numbers.iter().copied().fold(f64::INFINITY, f64::min),
                        Function::Max => numbers.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                        Function::Count => numbers.len() as f64,
                        _ => 0.0,
                    };
                    serde_json::Number::from_f64(n)
                        .map(Value::Number)
                        .unwrap_or(Value::Null)
                }
                Function::Abs => json_number(num(&vals[0]).abs()),
                Function::Round => {
                    let digits = num(vals.get(1).unwrap_or(&Value::Null)) as i32;
                    let scale = 10f64.powi(digits);
                    json_number((num(&vals[0]) * scale).round() / scale)
                }
                Function::Power => json_number(num(&vals[0]).powf(num(&vals[1]))),
                Function::Len => Value::String(text(&vals[0]))
                    .as_str()
                    .map_or(Value::Null, |_| {
                        Value::Number(serde_json::Number::from(text(&vals[0]).chars().count()))
                    }),
                Function::Upper => Value::String(text(&vals[0]).to_uppercase()),
                Function::Lower => Value::String(text(&vals[0]).to_lowercase()),
                Function::Coalesce => vals
                    .into_iter()
                    .find(|v| !matches!(v, Value::Null))
                    .unwrap_or(Value::Null),
                Function::If => unreachable!(),
            }
        }
    })
}

fn json_number(n: f64) -> Value {
    if !n.is_finite() {
        return Value::Null;
    }
    serde_json::Number::from_f64(n)
        .map(Value::Number)
        .unwrap_or(Value::Null)
}

fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

fn range_eval(e: &Expr, rows: &Value, f: Function) -> Result<Value, String> {
    let Expr::Range { col, from, to } = e else {
        return Err("not a range".to_string());
    };
    let numbers = rows
        .as_array()
        .into_iter()
        .flatten()
        .filter(|r| {
            r.get("_row")
                .and_then(Value::as_u64)
                .is_some_and(|n| n >= *from as u64 && n <= *to as u64)
        })
        .filter_map(|r| column(r, col))
        .filter(|v| !matches!(v, Value::Null))
        .map(|v| num(&v))
        .collect::<Vec<_>>();
    let result = match f {
        // An empty f64 sum is -0.0; adding 0.0 makes it a plain zero.
        Function::Sum => Some(0.0 + numbers.iter().sum::<f64>()),
        Function::Avg => {
            if numbers.is_empty() {
                None
            } else {
                Some(numbers.iter().sum::<f64>() / numbers.len() as f64)
            }
        }
        Function::Min => {
            if numbers.is_empty() {
                None
            } else {
                Some(numbers.iter().copied().fold(f64::INFINITY, f64::min))
            }
        }
        Function::Max => {
            if numbers.is_empty() {
                None
            } else {
                Some(numbers.iter().copied().fold(f64::NEG_INFINITY, f64::max))
            }
        }
        Function::Count => Some(numbers.len() as f64),
        _ => return Err("a range needs SUM, AVG, MIN, MAX or COUNT".to_string()),
    };
    Ok(result.map(json_number).unwrap_or(Value::Null))
}

/// The parsed tree as JSON, for the editor's formula hints and tests.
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
