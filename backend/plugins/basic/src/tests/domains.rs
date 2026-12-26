//! Domains by forms.

use super::*;

#[test]
fn a_domain_is_added_and_removed_by_forms_of_its_own() {
    let mut f = Fake::owner();
    let at = "/api/basic/settings/network";
    let route = "/api/basic/settings/{pane}";
    // No edge that hands out names: the section says so.
    f.set("/api/domains", json!({"available": false}));
    let page = html(&get(&mut f, route, at));
    no_script(&page);
    assert!(page.contains("data-testid=\"custom-domains\""));
    assert!(!page.contains("name=\"domain-add\""));

    let view = json!({
        "available": true, "eligible": true, "reason": null,
        "target": "b1.edge.example", "addresses": ["203.0.113.7"], "max_domains": 3,
        "domains": [{
            "domain": "cloud.example.org", "status": "waiting",
            "txt_name": "_losos-challenge.cloud.example.org", "txt_value": "abc",
            "txt_found": true, "points_here": false, "problem": "notPointing",
            "checked_at": null, "verified_at": null
        }]
    });
    f.set("/api/domains", view.clone());
    let page = html(&get(&mut f, route, at));
    no_script(&page);
    assert!(page.contains("name=\"domain-add\""));
    assert!(page.contains("name=\"domain-remove\" value=\"cloud.example.org\""));
    assert!(page.contains("b1.edge.example."));
    // A domain still waiting for its records: the page looks again.
    assert!(page.contains("http-equiv=\"refresh\" content=\"30\""));

    let r = handle_with(
        &mut f,
        &request("POST", route, at, "", "domain-add=Shop.Example.org.", &[]),
        1000,
    );
    assert_eq!(r.status, 303);
    assert_eq!(
        f.posted("/api/domains").as_deref(),
        Some(r#"{"domain":"shop.example.org"}"#)
    );
    assert!(cookies(&r)
        .iter()
        .any(|c| c.starts_with("losos_basic_flash=domadd;")));
    // Nothing went to the settings.
    assert!(f.posted("/api/apply").is_none());

    f.answers.insert(
        "/api/domains/remove".into(),
        Answer {
            status: 409,
            json: json!({"error": "That domain is not yours"}),
        },
    );
    let r = handle_with(
        &mut f,
        &request(
            "POST",
            route,
            at,
            "",
            "domain-remove=cloud.example.org",
            &[],
        ),
        1000,
    );
    let word = cookies(&r)
        .iter()
        .find_map(|c| c.strip_prefix("losos_basic_flash="))
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();
    assert!(word.starts_with("domfail."), "{word}");
    let after = handle_with(
        &mut f,
        &request("GET", route, at, "", "", &[("x-losos-basic-flash", &word)]),
        1000,
    );
    assert!(html(&after).contains("That domain is not yours"));
}
