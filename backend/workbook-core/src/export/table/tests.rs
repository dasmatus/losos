use super::{ShownField, Tables, Val};
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::json;

#[test]
fn names_are_cleaned_cut_and_numbered() {
    let mut tables = Tables::default();
    let long = "x".repeat(40);
    for name in ["a/b", "A_B", " ", &long, &long] {
        tables.add(name, &[], &[]);
    }
    let names: Vec<String> = tables
        .finish()
        .unwrap()
        .into_iter()
        .map(|table| table.name)
        .collect();
    assert_eq!(names[..3], ["a_b", "A_B 2", "Sheet"]);
    assert_eq!(names[3], "x".repeat(31));
    assert_eq!(names[4], "x".repeat(29) + " 2");
}

#[test]
fn cells_follow_their_fields() {
    let field = |name, column, number| {
        ShownField::build()
            .name(name)
            .column(column)
            .number(number)
            .done()
    };
    let fields = [field("Qty", "c0", true), field("Note", "c1", false)];
    let row = json!({ "cells": { "c0": { "raw": "=1", "value": "12" }, "c1": { "raw": "12" } } });
    let mut tables = Tables::default();
    tables.add("Data", &fields, &[row, json!({})]);
    let rows = &tables.finish().unwrap()[0].rows;
    assert_eq!(rows[0], [Val::Text("Qty".into()), Val::Text("Note".into())]);
    assert_eq!(rows[1], [Val::Num(12.0), Val::Text("12".into())]);
    assert_eq!(rows[2], [Val::Empty, Val::Empty]);
}

#[test]
fn a_number_no_file_can_hold_is_empty() {
    assert_eq!(Val::of(Some(&json!("inf")), true), Val::Empty);
    assert_eq!(Val::of(Some(&json!("inf")), false), Val::Text("inf".into()));
    assert_eq!(Val::of(Some(&json!(true)), true), Val::Bool(true));
    assert_eq!(Val::of(None, true), Val::Empty);
}
