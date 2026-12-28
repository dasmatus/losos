//! What the integration registry contributes.

use std::collections::BTreeMap;

use losos_store_core::Registry;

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
    let items = Registry::items(body, &descriptions);
    let ids: Vec<_> = items.iter().map(|i| i.id().as_str()).collect();
    assert_eq!(
        ids,
        ["mcp:openchamber:own-notes", "mcp:openchamber:own-service"]
    );
    assert_eq!(*items[0].install_ref(), "local:npx own-notes");
    assert_eq!(*items[1].install_ref(), "http://127.0.0.1:8787/mcp");
}

#[test]
fn the_english_messages_give_a_real_description() {
    let body = "  en: {\n    'integrationsCatalog.entry.linear.description': 'Track issues.',\n  },\n  sk: {\n    'integrationsCatalog.entry.linear.description': 'Nezavisle.',\n  },";
    let got = Registry::descriptions(body);
    assert_eq!(got.len(), 1);
    assert_eq!(
        got["integrationsCatalog.entry.linear.description"],
        "Track issues."
    );
}

#[test]
fn a_hosted_remote_mcp_entry_is_rejected() {
    // OpenChamber registry: hosted SaaS MCP endpoints, no local command.
    let registry = r"export const CATALOG_ENTRIES: readonly CatalogEntry[] = [
  {
    id: 'linear',
    name: 'Linear',
    components: [{ kind: 'mcp', remote: { url: 'https://mcp.linear.app/mcp' } }],
  },
  {
    id: 'notion',
    name: 'Notion',
    components: [{ kind: 'mcp', remote: { url: 'https://mcp.notion.com/mcp' } }],
  },
];";
    let items = Registry::items(registry, &BTreeMap::new());
    assert!(items.is_empty(), "hosted SaaS MCPs must not be offered");
}

#[test]
fn a_local_command_and_a_loopback_http_mcp_are_kept() {
    let registry = r"export const CATALOG_ENTRIES: readonly CatalogEntry[] = [
  {
    id: 'local-notes',
    name: 'Local Notes',
    publisher: 'Local',
    components: [{ kind: 'mcp', auth: 'none', local: { command: ['npx', 'local-notes'] } }],
  },
  {
    id: 'own-service',
    name: 'Own Service',
    publisher: 'Local',
    components: [{ kind: 'mcp', remote: { url: 'http://127.0.0.1:8787/mcp' } }],
  },
  {
    id: 'notion',
    name: 'Notion',
    publisher: 'Notion',
    components: [{ kind: 'mcp', remote: { url: 'https://mcp.notion.com/mcp' } }],
  },
];";
    let items = Registry::items(registry, &BTreeMap::new());
    assert_eq!(items.len(), 2);
    assert!(items
        .iter()
        .any(|i| *i.install_ref() == "local:npx local-notes"));
    assert!(items
        .iter()
        .any(|i| *i.install_ref() == "http://127.0.0.1:8787/mcp"));
    assert!(items.iter().all(|i| *i.id() != "mcp:openchamber:notion"));
}
