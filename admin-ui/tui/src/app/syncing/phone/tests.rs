use super::*;

#[test]
fn a_phone_keeps_its_name_and_shares_it_with_no_other() {
    let [one, two] = [(); 2].map(|()| tempfile::tempdir().unwrap());
    let name = Phone::name(&one.path().join("app"), "iPhone");
    assert!(name.starts_with("iPhone ") && name.len() == 11, "{name}");
    assert_eq!(Phone::name(&one.path().join("app"), "iPhone"), name);
    // One in 65,536 of getting the same, so a few are asked.
    let others = (0..3).map(|at| two.path().join(at.to_string()));
    assert!(others
        .map(|at| Phone::name(&at, "iPhone"))
        .any(|other| other != name));
}
