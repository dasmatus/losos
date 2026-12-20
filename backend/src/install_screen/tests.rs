use super::*;
use losos_install_core::{Config, Format, Note, System};

#[test]
fn rows_encode_with_their_style_and_no_stray_separator() {
    let msgs = messages(&[
        Row::Head("A".into()),
        Row::Gap,
        Row::Current("B|C".into()),
        Row::Plain("D".into()),
    ]);
    assert_eq!(msgs, vec!["losos:#A||>B/C| D".to_string()]);
}

#[test]
fn a_long_status_goes_in_parts_cut_on_character_boundaries() {
    let rows: Vec<Row> = (0..40).map(|_| Row::Plain("✓  step".into())).collect();
    let msgs = messages(&rows);
    assert!(msgs.len() > 1);
    let (last, parts) = msgs.split_last().unwrap();
    assert!(last.starts_with("losos:"));
    let mut joined = String::new();
    for p in parts {
        let body = p.strip_prefix("losos+:").expect("a part");
        assert!(body.len() <= PART_BYTES);
        joined.push_str(body);
    }
    joined.push_str(last.strip_prefix("losos:").unwrap());
    assert_eq!(
        joined,
        rows.iter().map(Row::encode).collect::<Vec<_>>().join("|")
    );
}

#[test]
fn wrap_breaks_at_spaces_and_keeps_long_words_whole() {
    assert_eq!(wrap("one two three", 7), vec!["one two", "three"]);
    assert_eq!(wrap("a verylongword b", 4), vec!["a", "verylongword", "b"]);
    assert_eq!(wrap("", 10), [] as [std::string::String; 0]);
}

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
    let (list, owner) = steps(&full_plan());
    assert_eq!(list, vec![DOWNLOAD, DISKS, SEAL, SYSTEM, FINISH]);
    assert_eq!(owner, vec![0, 0, 0, 1, 1, 2, 2, 3, 3, 3, 4, 4]);
}

#[test]
fn the_test_mode_plan_has_the_disks_and_the_seal() {
    let p = std::path::PathBuf::from;
    let (list, owner) = steps(&[
        PlanStep::Note(Note::Drives(vec![])),
        PlanStep::EnsureKeyfile(p("/k")),
        PlanStep::WriteFile(p("/t"), String::new()),
        PlanStep::Format(Format::Script(p("/s")), p("/w")),
        PlanStep::Note(Note::Done),
    ]);
    assert_eq!(list, vec![DISKS]);
    assert_eq!(owner, vec![0; 5]);
}

#[test]
fn progress_marks_done_current_and_waiting_steps() {
    let (list, _) = steps(&full_plan());
    let rows = progress(&Progress {
        steps: list,
        current: 1,
        drives: vec!["/dev/vdb".into(), "/dev/vdc".into()],
        tpm: true,
        network_wait: None,
        activity: None,
    });
    assert_eq!(rows[1], Row::Muted("Onto /dev/vdb, /dev/vdc".into()));
    assert_eq!(rows[3], Row::Plain("✓  Download LosOS".into()));
    assert_eq!(
        rows[4],
        Row::Current("Erasing and encrypting the disks".into())
    );
    assert_eq!(
        rows[5],
        Row::Muted("Seal the disk key to the TPM chip".into())
    );
    assert!(!rows.iter().any(|r| matches!(r, Row::Warn(_))));
}

#[test]
fn progress_says_when_it_waits_for_a_network_and_when_there_is_no_tpm() {
    let rows = progress(&Progress {
        steps: vec![DOWNLOAD],
        current: 0,
        drives: vec!["/dev/sda".into()],
        tpm: false,
        network_wait: Some(12),
        activity: Some("Resolving github.com".into()),
    });
    assert!(rows.contains(&Row::Warn("No network yet (12 s)".into())));
    assert!(rows.contains(&Row::Strong("Now: Resolving github.com".into())));
    assert!(rows.contains(&Row::Warn("No TPM chip holds the disk key.".into())));
}

#[test]
fn the_endings_say_what_to_do_next() {
    assert!(finished(true, true).contains(&Row::Strong(
        "Remove the stick, then press any key to restart.".into()
    )));
    assert_eq!(
        finished(false, true)[0],
        Row::Head("The disks are ready".into())
    );
    assert!(finished(true, false).contains(&Row::Warn("No TPM chip holds the disk key.".into())));
    let f = failed("disko failed (exit status: 1); see the output above");
    assert_eq!(f[0], Row::Warn("The install failed".into()));
    assert!(f.contains(&Row::Plain(
        "disko failed (exit status: 1); see the output above.".into()
    )));
    let f = failed("nixos-install --root /mnt failed (exit status: 1); see the output above");
    assert!(f
        .iter()
        .any(|r| matches!(r, Row::Plain(t) if t.starts_with("nixos-install "))));
    let f = failed("no network: cache.nixos.org did not resolve within 30s");
    assert!(f
        .iter()
        .any(|r| matches!(r, Row::Plain(t) if t.starts_with("No network:"))));
}

#[test]
fn a_problem_offers_the_handbook_or_a_report() {
    let spikes = vec!["Memory use reached 96% for 14 s while installing the system.".to_owned()];
    let f = failed_with(
        "no space left on device",
        &[],
        &Offer::Documented {
            title: "Out of room".into(),
            url: "https://losos.dasmat.us/troubleshooting/out-of-room/".into(),
        },
    );
    assert!(f.contains(&Row::Strong(
        "The handbook explains this: Out of room".into()
    )));
    assert!(f.contains(&Row::Muted(
        "On a phone or another computer: losos.dasmat.us/troubleshooting/out-of-room/".into()
    )));
    assert!(f.contains(&Row::Muted("Press any key for a shell.".into())));
    let f = failed_with("disko failed (exit status: 1)", &spikes, &Offer::Report);
    assert!(f.contains(&Row::Warn("While it ran".into())));
    assert!(f.contains(&Row::Strong(
        "Press R to send a report of this to the LosOS developers.".into()
    )));
    assert!(f.contains(&Row::Muted("Press any other key for a shell.".into())));
    let done = finished_with(true, true, &spikes, &Offer::Report);
    assert!(done.contains(&Row::Strong(
        "Remove the stick, then press any other key to restart.".into()
    )));
    assert!(send_code("https://github.com/login/device", "ABCD-1234")
        .contains(&Row::Strong("github.com/login/device".into())));
}

#[test]
fn the_menu_counts_down() {
    let rows = firmware_menu("Secure Boot: enabled.", 27);
    assert!(rows
        .iter()
        .any(|r| matches!(r, Row::Muted(t) if t.contains("in 27 s"))));
}
