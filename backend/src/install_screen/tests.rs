use super::*;
use losos_install_core::{Config, Format, Note, System};

fn full_plan() -> Vec<PlanStep<Extra>> {
    let p = std::path::PathBuf::from;
    vec![
        PlanStep::Note(Note::Drives(vec![])),
        PlanStep::EnsureKeyfile(p("/k")),
        PlanStep::FetchConfig(Config::Copy(p("/u")), p("/w")),
        PlanStep::WriteFile(p("/w/t"), String::new()),
        PlanStep::Format(Format::Flake("install".into()), p("/w")),
        PlanStep::Custom(Extra::Log("sealing".into())),
        PlanStep::EnrollTpm(p("/dev/x"), p("/k")),
        PlanStep::BindMount(p("/a"), p("/b")),
        PlanStep::CopySecret(p("/k"), p("/c")),
        PlanStep::Install(System::Closure(p("/s")), p("/w"), p("/mnt")),
        PlanStep::LayConfig(p("/w"), p("/d")),
        PlanStep::Note(Note::Done),
    ]
}

#[test]
fn every_action_belongs_to_the_step_it_prepares() {
    let (list, owner) = PlanSteps::of(&full_plan());
    assert_eq!(
        list,
        vec![
            Step::download(),
            Step::disks(),
            Step::seal(),
            Step::system(),
            Step::finish()
        ]
    );
    assert_eq!(owner, vec![0, 0, 0, 1, 1, 2, 2, 3, 3, 3, 4, 4]);
}

#[test]
fn the_test_mode_plan_has_the_disks_and_the_seal() {
    let p = std::path::PathBuf::from;
    let (list, owner) = PlanSteps::of(&[
        PlanStep::Note(Note::Drives(vec![])),
        PlanStep::EnsureKeyfile(p("/k")),
        PlanStep::WriteFile(p("/t"), String::new()),
        PlanStep::Format(Format::Script(p("/s")), p("/w")),
        PlanStep::Note(Note::Done),
    ]);
    assert_eq!(list, vec![Step::disks()]);
    assert_eq!(owner, vec![0; 5]);
}
