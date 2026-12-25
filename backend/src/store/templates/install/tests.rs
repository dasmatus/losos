use super::*;

#[test]
fn an_install_makes_the_folders_writes_once_and_keeps_a_copy_already_there() {
    let mut fake = crate::fake::FakeLosos::new();
    let request = InstallRequest::build()
        .item_id("template:losos:din-5008-form-b".into())
        .target(crate::store::InstallTarget::Box)
        .assistant_slug(None)
        .values(None)
        .run_as(None)
        .done();
    fake.cloud_answers_mut()
        .extend([(201, Vec::new()), (405, Vec::new()), (201, Vec::new())]);
    let answer = TemplateCopy::install(&mut fake, &request, "notshared").expect("installs");
    assert_eq!(
        *fake.cloud_calls(),
        [
            "mkcol notshared /Templates",
            "mkcol notshared /Templates/Germany",
            "put notshared /Templates/Germany/Letter, DIN 5008 Form B.tmplt",
        ]
    );
    assert_eq!(answer["kind"], "template");
    assert_eq!(answer["keptExisting"], false);
    fake.cloud_answers_mut()
        .extend([(405, Vec::new()), (405, Vec::new()), (412, Vec::new())]);
    let again = TemplateCopy::install(&mut fake, &request, "notshared").expect("installs again");
    assert_eq!(again["keptExisting"], true);
    fake.cloud_answers_mut().extend([(507, Vec::new())]);
    assert!(TemplateCopy::install(&mut fake, &request, "notshared").is_err());
    assert_eq!(fake.load_store().expect("store").installed().len(), 2);
    assert_eq!(again["cloudUser"], "notshared");
}

#[test]
fn a_template_is_listed_and_removed_only_for_whoever_installed_it() {
    let mut fake = crate::fake::FakeLosos::new();
    let request = InstallRequest::build()
        .item_id("template:losos:din-5008-form-b".into())
        .target(crate::store::InstallTarget::Box)
        .assistant_slug(None)
        .values(None)
        .run_as(None)
        .done();
    fake.cloud_answers_mut()
        .extend([(201, Vec::new()), (201, Vec::new()), (201, Vec::new())]);
    let alice = TemplateCopy::install(&mut fake, &request, "alice").expect("installs");
    let id = alice["id"].as_str().expect("id").to_string();
    let seen = |f: &mut crate::fake::FakeLosos, who| {
        crate::store::installed(f, who).expect("lists").total()
    };
    assert_eq!(seen(&mut fake, "alice"), 1);
    assert_eq!(seen(&mut fake, "bob"), 0);
    assert!(crate::store::cmd_remove_as(&mut fake, &id, true, "bob").is_err());
    assert!(crate::store::cmd_remove_as(&mut fake, &id, false, "alice").is_ok());
}
