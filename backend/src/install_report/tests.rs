use super::*;

#[test]
fn the_client_id_is_the_credential_or_nothing() {
    let dir = std::env::temp_dir().join(format!("losos-report-cred-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    assert_eq!(client_id_in(&dir), None);
    std::fs::write(dir.join(CLIENT_ID_CREDENTIAL), "\n").unwrap();
    assert_eq!(client_id_in(&dir), None);
    std::fs::write(dir.join(CLIENT_ID_CREDENTIAL), "Iv23test\n").unwrap();
    assert_eq!(client_id_in(&dir).as_deref(), Some("Iv23test"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_failure_leaves_the_screen_pointer_out() {
    let f = failure(&format!(
        "/etc/losos/disko-script failed (exit status: 7); {}",
        Stop::tty2_hint()
    ));
    assert_eq!(f.message, "/etc/losos/disko-script failed (exit status: 7)");
}

#[test]
fn a_stretch_is_reported_as_it_was_seen() {
    let stretch = |step: &str| {
        Stretch::build()
            .resource(spikes::Resource::Processor)
            .peak(97)
            .threshold(95)
            .seconds(61)
            .step(step.into())
            .top(vec![spikes::Process::build()
                .name("nix".into())
                .rss_mib(3000)
                .cpu_percent(100)
                .done()])
            .samples(vec![96, 97])
            .done()
    };
    let spike = Spike::build()
        .resource(Resource::Cpu)
        .peak(97)
        .threshold(95)
        .seconds(61)
        .step("Unpacking".into())
        .top(vec![Process::build()
            .name("nix".into())
            .rss_mib(3000)
            .cpu_percent(100)
            .done()])
        .samples(vec![96, 97])
        .done();
    assert_eq!(
        Reported::fingerprint(&stretch("Unpacking")),
        spike.fingerprint()
    );
    assert_eq!(Reported::spike(&stretch("Unpacking")), spike);
}

#[test]
fn memory_in_use_is_what_is_not_available() {
    let meminfo = "MemTotal:        4000000 kB\nMemFree: 1 kB\nMemAvailable:     400000 kB\n";
    assert_eq!(memory_percent(meminfo), Some(90));
}
