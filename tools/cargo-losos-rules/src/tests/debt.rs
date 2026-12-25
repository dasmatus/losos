//! The per-crate record: debt follows moved code and never grows.

use std::collections::BTreeMap;

use crate::baseline::{Baseline, Counts};
use crate::debt::Debt;

fn holding(file: &str, count: usize) -> BTreeMap<String, Counts> {
    BTreeMap::from([(
        file.to_owned(),
        Counts::from([("open-field".to_owned(), count), ("constant".to_owned(), 1)]),
    )])
}

fn followed(held: &[&str], recorded: usize, found: usize) -> anyhow::Result<Baseline> {
    let was = holding("old.rs", recorded);
    let now = holding("new.rs", found);
    let mut baseline = Baseline {
        exclude: Vec::new(),
        baseline: was.clone(),
    };
    baseline.lower(&now);
    let held: Vec<String> = held.iter().map(|name| (*name).to_owned()).collect();
    Debt::follow(&mut baseline, &held, &was, &now)?;
    Ok(baseline)
}

#[test]
fn moved_code_takes_its_debt_along_but_no_other_rule() {
    let baseline = followed(&["open-field"], 3, 3).expect("the total is the same");
    assert_eq!(
        baseline.baseline,
        BTreeMap::from([(
            "new.rs".to_owned(),
            Counts::from([("open-field".to_owned(), 3)])
        )])
    );
}

#[test]
fn a_higher_total_is_refused() {
    let refused = followed(&["open-field"], 3, 4).expect_err("one is new");
    assert!(refused.to_string().contains("1 of them are new"));
    assert!(followed(&[], 3, 4).is_ok(), "a rule not held yet");
}
