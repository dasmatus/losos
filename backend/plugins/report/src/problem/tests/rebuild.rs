use super::*;
use alloc::vec::Vec;

/// What `nixos-rebuild` prints around a service that does not start.
struct Printed;

impl Printed {
    fn lines(text: &str) -> Vec<String> {
        text.lines().map(str::to_owned).collect()
    }

    fn switch() -> Vec<String> {
        Self::lines(
            "building '/nix/store/abc-etc.drv'...
switching to system configuration /nix/store/new
warning: the following units failed: losos-calls.service, eva-sync.service
\u{25cf} losos-calls.service - LosOS calls
Jan 02 12:41:44 box calls[1]: warning: the following units failed: made-up.service
switching to system configuration /nix/store/new failed (status 4)",
        )
    }
}

#[test]
fn the_switch_names_the_units_that_stopped_it() {
    let mut printed = Printed::switch();
    let both = ["losos-calls.service", "eva-sync.service"];
    assert_eq!(Rebuild::stopped_by(&printed), both);
    printed.push("warning: the following units failed: losos-calls.service".into());
    assert_eq!(Rebuild::stopped_by(&printed), ["losos-calls.service"]);
    printed.push("Failed to run activate script".into());
    assert_eq!(Rebuild::stopped_by(&printed), Vec::<String>::new());
    let build = Printed::lines("error: syntax error, unexpected end of file");
    assert_eq!(Rebuild::stopped_by(&build), Vec::<String>::new());
}

#[test]
fn a_rebuild_is_an_apply_or_the_nightly_update() {
    assert!(Rebuild::runs_in(
        "losos-rebuild-20270102114009-1961-0.service"
    ));
    assert!(Rebuild::runs_in("nixos-upgrade.service"));
    assert!(!Rebuild::runs_in("losos-calls.service"));
}

#[test]
fn a_problem_is_about_every_instance_of_its_unit() {
    let app = Problem {
        unit: Some("losos-app-immich.service".into()),
        ..crash()
    };
    assert!(app.is_about("losos-app-jellyfin.service"));
    assert!(!app.is_about("losos-cloud.service"));
    assert!(crash().is_about("losos-cloud.service"));
}

#[test]
fn a_report_holds_the_switch_and_not_the_build() {
    let lines = Printed::switch();
    let stamped = lines.iter().map(|l| format!("12:41 nixos-rebuild[7]: {l}"));
    let log = RebuildLog::new("losos-rebuild-7.service".into(), stamped.collect());
    let evidence = Evidence::default()
        .with_journal(vec!["no edge discovered yet".into()])
        .with_rebuild(Some(log));
    let report = crash().report(&System::default(), &evidence, &["box".to_owned()]);
    let body = report.body;
    assert!(body.contains("**losos-rebuild-7.service** failed because of this service."));
    assert!(body.contains("The box was changing its system"));
    assert!(body.contains("What losos-rebuild-7.service printed (5 lines)"));
    assert!(body.contains("no edge discovered yet"));
    assert!(body.contains("(status 4)") && !body.contains("abc-etc.drv"));
    assert!(body.contains("12:41:44 [name] calls[1]"));
    assert_eq!(report.fingerprint, crash().fingerprint());
}
