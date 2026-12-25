use super::*;
use crate::edge::edgeless_status;

enum Body {
    Off,
    On,
    Unset,
}

impl Body {
    fn text(&self) -> &'static str {
        match self {
            Self::Off => "{\n  losos.t3code.enable = false;\n}\n",
            Self::On => "{\n  losos.t3code.enable = true; # my agents\n}\n",
            Self::Unset => "{\n  losos.hostName = \"box\";\n}\n",
        }
    }

    fn change(&self, after: &Self, edge: &EdgeStatus) -> Result<(), EdgeOnlyRefused> {
        EdgeOnly::check(self.text(), after.text(), edge)
    }
}

#[test]
fn t3_code_is_not_turned_on_without_an_edge() {
    let none = edgeless_status();
    for before in [Body::Off, Body::Unset] {
        let refused = before.change(&Body::On, &none).unwrap_err();
        assert_eq!(refused.setting(), "losos.t3code.enable");
        assert!(refused
            .to_string()
            .contains("T3 Code works only through an edge"));
    }
}

#[test]
fn t3_code_already_on_can_stay_and_can_go() {
    let none = edgeless_status();
    assert!(Body::On.change(&Body::On, &none).is_ok());
    assert!(Body::On.change(&Body::Off, &none).is_ok());
    assert!(Body::On.change(&Body::Unset, &none).is_ok());
}

#[test]
fn an_edge_in_reach_lets_t3_code_on() {
    let mut some = edgeless_status();
    some.reachable = true;
    assert!(Body::Unset.change(&Body::On, &some).is_ok());
}

#[test]
fn apply_is_refused_and_writes_nothing() {
    let mut fake = crate::fake::FakeLosos::new();
    fake.edge = edgeless_status();
    let before = fake.config.clone();
    let refused = crate::losos::cmd_apply(&mut fake, Body::On.text()).unwrap_err();
    assert!(refused.downcast_ref::<EdgeOnlyRefused>().is_some());
    assert_eq!(fake.config, before);
    fake.edge.reachable = true;
    crate::losos::cmd_apply(&mut fake, Body::On.text()).unwrap();
}
