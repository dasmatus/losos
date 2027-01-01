use super::{Ending, Offer, Product, Row};
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

fn plain_finish(installed: bool, tpm: bool) -> Vec<Row> {
    Ending::finished(Product::Box, installed, tpm, &[], &Offer::None)
}

fn failure_line(error: &str) -> String {
    Ending::failed(error, &[], &Offer::None)
        .into_iter()
        .find_map(|row| match row {
            Row::Plain(text) => Some(text),
            _ => None,
        })
        .expect("the error is on the panel")
}

#[test]
fn a_finish_says_what_to_do_next() {
    assert!(plain_finish(true, true).contains(&Row::Strong(
        "Remove the stick, then press any key to restart.".into()
    )));
    assert_eq!(
        plain_finish(false, true)[0],
        Row::Head("The disks are ready".into())
    );
    assert!(
        plain_finish(true, false).contains(&Row::Warn("No TPM chip holds the disk key.".into()))
    );
}

#[test]
fn a_failure_reads_as_a_sentence_and_a_command_keeps_its_spelling() {
    let failed = Ending::failed("disko failed (exit status: 1)", &[], &Offer::None);
    assert_eq!(failed[0], Row::Warn("The install failed".into()));
    assert_eq!(
        failure_line("disko failed (exit status: 1); see the output above"),
        "disko failed (exit status: 1); see the output above."
    );
    assert!(failure_line(
        "nixos-install --root /mnt failed (exit status: 1); see the output above"
    )
    .starts_with("nixos-install "));
    assert!(
        failure_line("no network: cache.nixos.org did not resolve within 30s")
            .starts_with("No network:")
    );
}

#[test]
fn a_problem_offers_the_handbook_or_a_report() {
    let spikes = vec!["Memory use reached 96% for 14 s while installing the system.".to_owned()];
    let documented = Ending::failed(
        "no space left on device",
        &[],
        &Offer::Documented {
            title: "Out of room".into(),
            url: "https://losos.dasmat.us/troubleshooting/out-of-room/".into(),
        },
    );
    assert!(documented.contains(&Row::Strong(
        "The handbook explains this: Out of room".into()
    )));
    assert!(documented.contains(&Row::Muted(
        "On a phone or another computer: losos.dasmat.us/troubleshooting/out-of-room/".into()
    )));
    assert!(documented.contains(&Row::Muted("Press any key for a shell.".into())));
    let reported = Ending::failed("disko failed (exit status: 1)", &spikes, &Offer::Report);
    assert!(reported.contains(&Row::Warn("While it ran".into())));
    assert!(reported.contains(&Row::Strong(
        "Press R to send a report of this to the LosOS developers.".into()
    )));
    assert!(reported.contains(&Row::Muted("Press any other key for a shell.".into())));
    let done = Ending::finished(Product::Box, true, true, &spikes, &Offer::Report);
    assert!(done.contains(&Row::Strong(
        "Remove the stick, then press any other key to restart.".into()
    )));
}
