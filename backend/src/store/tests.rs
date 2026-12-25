use super::*;

#[test]
fn the_integration_registry_keeps_local_and_self_hosted_mcps_only() {
    let body = r"export const CATALOG_ENTRIES: readonly CatalogEntry[] = [
  {
    id: 'linear',
    name: 'Linear',
    publisher: 'Linear',
    verified: true,
    descriptionKey: 'integrationsCatalog.entry.linear.description',
    categories: ['product'],
    homepage: 'https://linear.app',
    components: [
      { kind: 'mcp', auth: 'oauth', remote: { url: 'https://mcp.linear.app/mcp' } },
      { kind: 'skill', source: 'openai/skills', subpath: 'skills/.curated/linear' },
    ],
  },
  {
    id: 'own-notes',
    name: 'Own Notes',
    publisher: 'Local',
    components: [{ kind: 'mcp', auth: 'none', local: { command: ['npx', 'own-notes'] } }],
  },
  {
    id: 'own-service',
    name: 'Own Service',
    publisher: 'Local',
    components: [{ kind: 'mcp', remote: { url: 'http://127.0.0.1:8787/mcp' } }],
  },
  {
    id: 'me',
    name: 'Me',
    publisher: 'X',
    components: [{ kind: 'mcp', auth: 'none', local: { command: ['npx', 'me'] } }],
  },
];";
    let mut descriptions = BTreeMap::new();
    descriptions.insert(
        "integrationsCatalog.entry.linear.description".into(),
        "Track issues and projects.".into(),
    );
    let items = parse_openchamber(body, &descriptions);
    let ids: Vec<_> = items.iter().map(|i| i.id.as_str()).collect();
    assert_eq!(
        ids,
        ["mcp:openchamber:own-notes", "mcp:openchamber:own-service"]
    );
    assert_eq!(items[0].install_ref, "local:npx own-notes");
    assert_eq!(items[1].install_ref, "http://127.0.0.1:8787/mcp");
}

#[test]
fn the_english_messages_give_a_real_description() {
    let body = "  en: {\n    'integrationsCatalog.entry.linear.description': 'Track issues.',\n  },\n  sk: {\n    'integrationsCatalog.entry.linear.description': 'Nezavisle.',\n  },";
    let got = parse_descriptions(body);
    assert_eq!(got.len(), 1);
    assert_eq!(
        got["integrationsCatalog.entry.linear.description"],
        "Track issues."
    );
}

#[test]
fn frontmatter_names_a_skill_and_a_changed_upstream_costs_no_panic() {
    let good =
        "---\nname: architect\ndescription: \"Sketch the shape first.\"\n---\n\n# Architect\n";
    assert_eq!(
        parse_frontmatter(good),
        Some(("architect".into(), "Sketch the shape first.".into()))
    );
    assert!(parse_frontmatter("# no frontmatter").is_none());
    let tree = r#"{"tree":[{"path":"skills/architect/SKILL.md","type":"blob"},{"path":"skills/docx/SKILL.md","type":"blob"}]}"#;
    let spec = parse_source_spec("backnotprop/pstack").unwrap();
    assert_eq!(skill_paths(&spec, tree), vec!["skills/architect/SKILL.md"]);
}

#[test]
fn a_custom_source_is_only_owner_repo_subpath_and_ref() {
    assert_eq!(
        parse_source_spec("owner/repo/skills/nested#v1.2").unwrap(),
        (
            "owner".into(),
            "repo".into(),
            "skills/nested".into(),
            "v1.2".into()
        )
    );
    for bad in [
        "https://evil.example/repo",
        "owner/repo/../../etc",
        "owner/repo/./etc",
        "owner/repo?x=1",
        "owner",
        "owner/repo#http://evil",
        "../repo",
    ] {
        assert!(parse_source_spec(bad).is_err(), "{bad}");
    }
}

#[test]
fn only_allowlisted_https_hosts_may_be_fetched() {
    for good in [OPENCHAMBER_REGISTRY_URL, &ServiceQuery::Redis.url()] {
        assert!(CatalogueUrl::check(good).is_ok(), "{good}");
    }
    for bad in [
        "http://hub.docker.com/v2/search/repositories/",
        "https://www.mcphub.ai/api/servers",
        "https://127.0.0.1/api",
        "https://localhost/api",
        "https://192.168.1.1/api",
        "https://hub.docker.com@evil.example/x",
        "https://evil.example/x",
        "file:///etc/passwd",
    ] {
        assert!(CatalogueUrl::check(bad).is_err(), "{bad}");
    }
}

#[test]
fn requests_validate_their_shapes_before_anything_is_written() {
    let good = serde_json::json!({
        "itemId": "mcp:curated:filesystem", "target": "assistant",
        "assistantSlug": "main-bot", "values": {"path": "/srv"}
    });
    assert!(InstallRequest::parse(&good).is_ok());
    for bad in [
        serde_json::json!({"itemId":"x","target":"assistant"}),
        serde_json::json!({"itemId":"../x","target":"box"}),
        serde_json::json!({"itemId":"x","target":"cloud"}),
    ] {
        assert!(InstallRequest::parse(&bad).is_err(), "{bad}");
    }
    assert!(InstallRequest::parse(&serde_json::json!({
        "itemId": "x", "target": "box", "values": {}
    }))
    .is_ok());
    let link = serde_json::json!({"itemId":"tag-skill:find","mode":"link","values":{"secret":"x"}});
    assert!(ShareRequest::parse(&link).is_err());
    let git = serde_json::json!({"itemId":"tag-skill:find","mode":"git","repoUrl":"git@github.com:me/private.git"});
    assert!(ShareRequest::parse(&git).is_ok());
}

#[test]
fn a_state_document_has_exactly_the_aggregate_shape() {
    let state = State::default();
    let doc = serde_json::to_value(&state).unwrap();
    assert_eq!(doc, serde_json::json!({"installed": [], "shares": []}));
}

#[test]
fn the_list_leaves_out_what_an_item_was_set_up_with() {
    let mut f = crate::fake::FakeLosos::new();
    let kept: StoreInstalled = serde_json::from_value(serde_json::json!({
        "id": "ins-1", "itemId": "service:redis", "kind": "service", "name": "Redis",
        "source": "Docker Hub", "publisher": "redis", "installRef": "redis:8",
        "target": "box", "values": { "REDIS_USER": "eva" }, "installedAt": "2026-01-01T00:00:00Z",
    }))
    .unwrap();
    f.store.installed = vec![kept.clone()];
    let listed = StoreInstalledList::shown_to(&mut f, "eva").unwrap();
    assert_eq!(listed.items[0].name, "Redis");
    assert_eq!(listed.items[0].values, None);
    assert_eq!(f.store.installed, [kept], "the box still has them");
}
