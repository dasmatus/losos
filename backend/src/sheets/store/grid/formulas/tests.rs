use super::super::super::{Field, FieldKind};
use super::super::reads::Reads;
use super::Formulas;
use losos_sheets_core::Formula;
use losos_workbook_core::grid::work::GridWork;
use serde_json::{json, Value};

/// Rows 1 to `count` with a number, a text and one formula each.
struct Grid {
    count: u64,
    source: &'static str,
}

impl Grid {
    fn table(&self) -> Vec<Value> {
        (1..=self.count)
            .map(|row| json!({ "_row": row, "A": row, "B": "text", "C": self.source }))
            .collect()
    }

    /// The table's formulas with these bounds.
    fn within(&self, reads_left: u64, text_left: usize) -> Formulas {
        let rows = self.table();
        let work = GridWork::within(&rows, reads_left, text_left);
        Formulas { rows, work }
    }

    /// The formula cell of each row, computed by `formulas`.
    fn cells(&self, formulas: Formulas) -> Vec<Value> {
        let mut out: Vec<Value> = (1..=self.count)
            .map(|row| {
                json!({ "_row": row, "cells": { "c2": { "raw": self.source, "value": self.source } } })
            })
            .collect();
        let field = Field {
            id: "f".into(),
            sheet: "s".into(),
            name: "Sum".into(),
            kind: FieldKind::Formula,
            position: 2,
            column: "c2".into(),
        };
        formulas.fill(&[field], &mut out);
        out.iter().map(|row| row["cells"]["c2"].clone()).collect()
    }
}

#[test]
fn every_formula_sees_the_whole_table_it_names() {
    for source in [
        "=A*2",
        "=SUM(A1:A9)",
        "=A3+A3+A5",
        "=SUM(A2:A4)+MAX(A3:A8)+A1",
        "=IF(A>4, B2, A99)",
        "=COUNT(A100:A200)",
        "=B1 & B",
    ] {
        let grid = Grid { count: 9, source };
        let table = grid.table();
        let whole = Value::Array(table.clone());
        let cells = grid.cells(Formulas::new(table.clone()));
        for (cell, row) in cells.iter().zip(&table) {
            let expected = Formula::parse(source).unwrap().evaluate(row, &whole);
            assert_eq!(cell["value"], expected.unwrap(), "{source}");
        }
    }
}

#[test]
fn a_formula_reads_only_the_rows_it_names() {
    let numbers: Vec<u64> = (1..=100).collect();
    let places = |source: &str| Reads::of(&Formula::parse(source).unwrap()).places(&numbers);
    assert_eq!(places("=A*2+B"), [] as [(usize, usize); 0]);
    assert_eq!(places("=A7"), [(6, 7)]);
    assert_eq!(places("=SUM(A2:A5)+SUM(A4:A9)+A50"), [(1, 9), (49, 50)]);
    assert_eq!(places("=A500"), [] as [(usize, usize); 0]);
}

#[test]
fn a_full_grid_of_row_formulas_is_computed() {
    let grid = Grid {
        count: 10_000,
        source: "=A*2",
    };
    // A read of its own row each is all these may take.
    let cells = grid.cells(grid.within(20_000, 0));
    assert_eq!(cells[9_999]["value"], json!(20_000.0));
    assert!(cells.iter().all(|cell| cell.get("error").is_none()));
}

#[test]
fn formulas_past_the_limit_say_so_and_keep_their_source() {
    let grid = Grid {
        count: 9,
        source: "=SUM(A1:A9)",
    };
    let cells = grid.cells(grid.within(25, 0));
    assert_eq!(cells[1]["value"], json!(45.0));
    assert_eq!(cells[2]["value"], "=SUM(A1:A9)");
    assert!(cells[2]["error"].as_str().unwrap().contains("too many"));

    let text = Grid {
        count: 9,
        source: "=B & B",
    };
    let cells = text.cells(text.within(1000, 16));
    assert_eq!(cells[1]["value"], "texttext");
    assert!(cells[2]["error"].as_str().unwrap().contains("too much"));
}
