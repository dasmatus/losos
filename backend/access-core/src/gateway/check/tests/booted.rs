use super::*;
use crate::gateway::eventlog::{tests::log, EventLog};
use crate::gateway::tpm::{Algorithm, Attest};

/// A quote over what a gateway holds after the firmware started `apps`, and
/// the answer that carries it, both as an honest gateway sends them.
fn booted(apps: &[[u8; 32]]) -> (Attest, AttestAnswer) {
    let bytes = log(apps);
    let pcr4 = EventLog::new(&EventLog::parse(&bytes).unwrap()).replay(4);
    let values = [pcr4, [11; 32], [15; 32]];
    let attest = Attest::build()
        .extra_data(vec![])
        .reset_count(1)
        .restart_count(0)
        .selection(vec![(Algorithm::Sha256.id(), vec![4, 11, 15])])
        .pcr_digest(Pcr::quoted(&values).to_vec())
        .done();
    let names = Measured::pcrs().map(|index| index.to_string());
    let answer = AttestAnswer::build()
        .secret(String::new())
        .attest(String::new())
        .signature(String::new())
        .pcrs(names.into_iter().zip(values.map(hex::encode)).collect())
        .event_log(STANDARD.encode(bytes))
        .done();
    (attest, answer)
}

/// The anchors of a box that knows one image, made of two programs.
fn one_image() -> Anchors {
    let mut anchors = anchors();
    anchors.set_images(vec![Image::build()
        .name("gateway-1".into())
        .pcr11(hex::encode([11; 32]).to_uppercase())
        .apps(vec![
            hex::encode([3; 32]),
            hex::encode([4; 32]).to_uppercase(),
        ])
        .done()]);
    anchors
}

/// The image a box takes the gateway for.
fn image(apps: &[[u8; 32]], anchors: &Anchors) -> Result<String, Refusal> {
    let (attest, answer) = booted(apps);
    let measured = Measured::read(&attest, &answer)?;
    Ok(measured.image(&answer, anchors)?.name().clone())
}

#[test]
fn only_the_published_programs_make_the_published_image() {
    let known = one_image();
    assert_eq!(image(&[[3; 32], [4; 32]], &known), Ok("gateway-1".into()));
    assert_eq!(image(&[[3; 32], [5; 32]], &known), Err(Refusal::BootPath));
    assert_eq!(image(&[], &known), Err(Refusal::BootPath));
    assert_eq!(image(&[[3; 32]], &anchors()), Err(Refusal::UnknownImage));
}

#[test]
fn another_log_and_other_values_are_forged() {
    let (attest, mut answer) = booted(&[[3; 32]]);
    answer.set_event_log(STANDARD.encode(log(&[[4; 32]])));
    let measured = Measured::read(&attest, &answer).unwrap();
    assert_eq!(
        measured.image(&answer, &one_image()).unwrap_err(),
        Refusal::Forged("the event log is not the history of PCR 4")
    );
    answer.pcrs_mut().insert("15".into(), hex::encode([0; 32]));
    assert_eq!(
        Measured::read(&attest, &answer).err(),
        Some(Refusal::Forged("the PCR values are not the ones quoted"))
    );
    answer.pcrs_mut().remove("15");
    assert_eq!(
        Measured::read(&attest, &answer).err(),
        Some(Refusal::Malformed("PCR 15 is missing".into()))
    );
}
