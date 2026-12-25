use super::*;

#[test]
fn an_edgeless_install_writes_the_switch_and_a_stock_one_does_not() {
    let stock = plan_install(&opts(), &targets()).unwrap().0;
    let o = Options {
        edgeless: true,
        ..opts()
    };
    let edgeless = plan_install(&o, &targets()).unwrap().0;
    let target = |acts: &[Step<Extra>]| {
        acts.iter()
            .find_map(|a| match a {
                Step::WriteFile(p, body) if p.ends_with("install-target.nix") => Some(body.clone()),
                _ => None,
            })
            .unwrap()
    };
    assert!(!target(&stock).contains("edgeless"));
    let t = target(&edgeless);
    assert!(t.ends_with("  losos.edgeless = true;\n}\n"), "{t}");
    assert_eq!(t.matches('{').count(), t.matches('}').count());
}

#[test]
fn a_mediums_edge_is_written_or_refused_before_any_disk() {
    let named = |url: &str, edgeless| {
        let o = Options {
            official_edge: Some(url.into()),
            emit_target: Some(PathBuf::from("/t")),
            edgeless,
            ..opts()
        };
        plan_install(&o, &targets()).map(|p| format!("{:?}", p.0))
    };
    let plan = named("https://edge.test", false).unwrap();
    assert!(plan.contains("registrarUrl = lib.mkDefault"), "{plan}");
    let typed = named("https://edge.test", true).unwrap();
    assert!(typed.contains("losos.edgeless = true;") && !typed.contains("registrarUrl"));
    assert!(named("edge.test", false).is_err());
}

#[test]
fn an_edgeless_install_refuses_an_edge_tang_key() {
    let o = Options {
        edgeless: true,
        tpm: true,
        tang: vec![Tang {
            url: "https://register.example/tang/box".into(),
            thumbprint: "x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk".into(),
            required: true,
        }],
        ..opts()
    };
    assert_eq!(
        plan_install(&o, &targets()).unwrap_err(),
        EDGELESS_TANG_EDGE
    );
}

#[test]
fn the_report_client_id_goes_to_the_box_only_when_the_medium_has_one() {
    let handover = |a: &Step<Extra>| matches!(a, Step::Custom(Extra::HandOver(p, _)) if p == Path::new(REPORT_CLIENT_ID_HANDOVER));
    let acts = plan_install(&opts(), &targets()).unwrap().0;
    assert!(!acts.iter().any(handover));

    let o = Options {
        report_client_id: Some("Iv23test".into()),
        ..opts()
    };
    let acts = plan_install(&o, &targets()).unwrap().0;
    let at = |f: &dyn Fn(&Step<Extra>) -> bool| acts.iter().position(f).unwrap();
    let written = at(&handover);
    // Into /persist once nixos-install has made the tree, never onto
    // the throwaway /mnt tmpfs.
    assert!(at(&|a| matches!(a, Step::Install(..))) < written);
    assert!(matches!(&acts[written], Step::Custom(Extra::HandOver(_, id)) if id == "Iv23test"));
    assert!(REPORT_CLIENT_ID_HANDOVER.starts_with("/mnt/persist/"));
}

#[test]
fn the_box_is_named_in_the_clone_before_anything_builds_it() {
    let unnamed = plan_install(&opts(), &targets()).unwrap().0;
    assert!(!unnamed
        .iter()
        .any(|a| matches!(a, Step::Custom(Extra::NameBox(..)))));
    let o = Options {
        host_name: "calm-losos".into(),
        ..opts()
    };
    let acts = plan_install(&o, &targets()).unwrap().0;
    let at = |f: &dyn Fn(&Step<Extra>) -> bool| acts.iter().position(f).unwrap();
    let named = at(
        &|a| matches!(a, Step::Custom(Extra::NameBox(w, n)) if *w == o.flake_work && n == "calm-losos"),
    );
    assert!(at(&|a| matches!(a, Step::FetchConfig(..))) < named);
    assert!(named < at(&|a| matches!(a, Step::Format(Format::Flake(_), _))));
    assert!(named < at(&|a| matches!(a, Step::Install(..))));
}
