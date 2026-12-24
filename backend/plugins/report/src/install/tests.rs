use super::*;
use alloc::{borrow::ToOwned, format, string::String, vec, vec::Vec};

fn spike() -> Spike {
    Spike {
        resource: Resource::Memory,
        peak: 96,
        threshold: 90,
        seconds: 14,
        step: "Installing the system (substituting from cache)".into(),
        top: vec![Process {
            name: "nix".into(),
            rss_mib: 2210,
            cpu_percent: 180,
        }],
        samples: (90..97).collect(),
    }
}

#[test]
fn a_failure_report_says_where_it_stopped_and_fits_on_github() {
    let failure = Failure {
        step: "Erasing and encrypting the disks".into(),
        position: (2, 5),
        message: "disko failed (exit status: 1)".into(),
        log: (0..300)
            .map(|i| format!("line {i} {}", "x".repeat(400)))
            .collect(),
    };
    let system = System {
        release: "v0.6.1, x86_64".into(),
        firmware: "UEFI".into(),
        ..System::default()
    };
    let journal: Vec<String> = (0..200).map(|i| format!("journal {i}")).collect();
    let report = failure_report(&failure, "/dev/vda", &system, &journal, &[spike()]);
    assert!(report
        .title
        .starts_with("Installer: disko failed (exit status: 1) ["));
    assert!(report
        .body
        .contains("**Erasing and encrypting the disks** (step 2 of 5)"));
    assert!(report.body.contains("| Disks | /dev/vda |"));
    assert!(report
        .body
        .contains("Memory use reached 96% for 14 s while installing the system"));
    assert!(report.body.contains("line 299 "));
    assert!(report.body.contains("earlier lines left out"));
    assert!(report.body.len() < 65_536);
    assert_eq!(documented(&failure), None);
}

#[test]
fn a_spike_report_names_its_first_spike_and_numbers_do_not_split_it() {
    let report = spike_report(&[spike()], &System::default(), true).unwrap();
    assert!(report
        .title
        .starts_with("Installer: memory use reached 96% while installing the system"));
    assert!(report.body.contains("The install finished."));
    assert!(report.body.contains("nix"));
    let other = Spike {
        peak: 99,
        seconds: 3,
        ..spike()
    };
    assert_eq!(other.fingerprint(), spike().fingerprint());
    let cpu = Spike {
        resource: Resource::Cpu,
        ..spike()
    };
    assert_ne!(cpu.fingerprint(), spike().fingerprint());
    assert_eq!(spike_report(&[], &System::default(), true), None);
    let early = Spike {
        step: String::new(),
        ..spike()
    };
    assert_eq!(
        early.line(),
        "Memory use reached 96% for 14 s before the first step."
    );
    let report = spike_report(&[early], &System::default(), true).unwrap();
    assert!(report
        .title
        .starts_with("Installer: memory use reached 96% before the first step"));
}

#[test]
fn no_network_is_documented() {
    let failure = Failure {
        message: "no network: github.com did not resolve within 600s".into(),
        ..Failure::default()
    };
    assert_eq!(
        documented(&failure).map(|k| k.page),
        Some("start/install".to_owned())
    );
}
