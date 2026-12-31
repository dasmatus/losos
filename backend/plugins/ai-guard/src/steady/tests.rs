use super::Steady;
use crate::Mode;

#[test]
fn only_the_wandering_is_turned_down() {
    let usual = Mode::Plain.options(8192, 700);
    let mut steady = usual.clone();
    Steady::ask(&mut steady);
    assert_eq!(steady["temperature"], 0.2);
    assert_eq!(steady["presence_penalty"], 0.0);
    for kept in ["num_ctx", "num_predict", "repeat_penalty", "stop"] {
        assert_eq!(steady[kept], usual[kept], "{kept}");
    }
}
