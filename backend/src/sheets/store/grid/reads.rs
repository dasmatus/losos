//! Which rows a formula reads.

use losos_sheets_core::Expr;
use losos_workbook_core::grid::refs::RowRefs;

/// The reader of a formula's references.
pub(super) struct Reads;

impl Reads {
    /// Walks the parsed formula, whose size the parser already bounds.
    pub(super) fn of(formula: &Expr) -> RowRefs {
        let mut reads = RowRefs::default();
        let mut waiting = vec![formula];
        while let Some(expr) = waiting.pop() {
            match expr {
                Expr::Num(_) | Expr::Str(_) | Expr::Bool(_) => {}
                Expr::Cell { row: None, .. } => *reads.own_mut() += 1,
                Expr::Cell { row: Some(row), .. } => {
                    reads.others_mut().push((*row as u64, *row as u64));
                }
                Expr::Range { from, to, .. } => reads.others_mut().push((*from as u64, *to as u64)),
                Expr::Unary(_, inner) => waiting.push(inner),
                Expr::Binary(_, left, right) => waiting.extend([&**left, &**right]),
                Expr::Call(_, args) => waiting.extend(args),
            }
        }
        reads
    }
}
