use alloc::format;
use alloc::string::ToString;

use super::{AppData, DataOp, Draft, Limit, Name};
use serde_json::{json, Value};

fn op(doc: &Value) -> DataOp {
    DataOp::parse(doc).unwrap()
}

/// The sentence a write to `data` is refused with.
fn refusal(data: &mut AppData, doc: &Value) -> alloc::string::String {
    data.apply(&op(doc), 0).unwrap_err().to_string()
}

#[test]
fn data_writes_are_bounded() {
    let mut data = AppData::default();
    let big = "x".repeat(Limit::ItemBytes.size());
    let add = json!({"op": "add", "collection": "notes", "value": {"t": big}});
    assert!(refusal(&mut data, &add).contains("at most 32 KiB"));
    let add = json!({"op": "add", "collection": "no tes", "value": {}});
    assert!(refusal(&mut data, &add).contains("letters, digits"));
    let update = json!({"op": "update", "collection": "notes", "id": "i9", "value": {}});
    assert!(refusal(&mut data, &update).contains("no such entry"));
    let chunk = "y".repeat(30 * 1024);
    let add = op(&json!({"op": "add", "collection": "notes", "value": {"t": chunk}}));
    let full = (0..80).find_map(|_| data.apply(&add, 0).err()).unwrap();
    assert!(full.reason().contains("at most 2 MiB"));
}

#[test]
fn an_app_names_so_many_collections_and_values() {
    let mut data = AppData::default();
    for at in 0..Limit::Names.size() {
        let set = json!({"op": "set", "key": format!("k{at}"), "value": at});
        data.apply(&op(&set), 0).unwrap();
    }
    let more = json!({"op": "set", "key": "more", "value": 1});
    assert_eq!(
        refusal(&mut data, &more),
        "an app keeps at most 32 collections and 32 values"
    );
    let known = json!({"op": "set", "key": "k0", "value": 9});
    assert_eq!(data.apply(&op(&known), 0).unwrap()["value"], 9);
}

#[test]
fn an_added_entry_gets_its_id_and_time_and_keeps_the_id() {
    let mut data = AppData::default();
    let add = json!({"op": "add", "collection": "notes", "value": {"t": 1, "id": "mine"}});
    let added = data.apply(&op(&add), 7).unwrap();
    assert_eq!(
        added["item"],
        json!({"t": 1, "id": "i1", "createdAt": 7000})
    );
    let update =
        json!({"op": "update", "collection": "notes", "id": "i1", "value": {"id": "x", "t": 2}});
    let updated = data.apply(&op(&update), 8).unwrap();
    assert_eq!(
        updated["item"],
        json!({"t": 2, "id": "i1", "createdAt": 7000})
    );
    assert_eq!(data.next_id(), 2);
}

#[test]
fn a_replaced_list_keeps_its_ids_and_an_entry_is_removed_once() {
    let mut data = AppData::default();
    let replace =
        json!({"op": "replace", "collection": "cards", "items": [{"id": "keep"}, {"id": ""}]});
    let replaced = data.apply(&op(&replace), 0).unwrap();
    assert_eq!(replaced["items"], json!([{"id": "keep"}, {"id": "i1"}]));
    let remove = op(&json!({"op": "remove", "collection": "cards", "id": "keep"}));
    assert_eq!(data.apply(&remove, 0).unwrap()["removed"], true);
    assert_eq!(data.apply(&remove, 0).unwrap()["removed"], false);
}

#[test]
fn an_operation_is_read_or_refused() {
    assert!(DataOp::parse(&json!({"op": "drop"})).is_none());
    assert!(DataOp::parse(&json!({"op": "add", "collection": "a", "value": 3})).is_none());
    assert!(DataOp::parse(&json!({"op": "remove", "collection": "a"})).is_none());
    assert!(DataOp::parse(&json!({"op": "replace", "collection": "a", "items": [1]})).is_none());
    assert!(matches!(
        DataOp::parse(&json!({"op": "set", "key": "k", "value": null})),
        Some(DataOp::Set { .. })
    ));
}

#[test]
fn a_document_from_before_ids_starts_at_one() {
    let data: AppData = serde_json::from_str("{}").unwrap();
    assert_eq!(data, AppData::default());
    assert_eq!(serde_json::to_value(&data).unwrap()["nextId"], 1);
}

#[test]
fn a_draft_is_read_and_its_name_and_size_checked() {
    let draft = Draft::parse(&json!({"name": " Notes ", "summary": " ", "source": " x "})).unwrap();
    assert_eq!(*draft.name(), "Notes");
    assert_eq!(*draft.summary(), None);
    assert_eq!(*draft.source(), " x ");
    assert!(Draft::parse(&json!({"name": "Notes"})).is_none());
    let said = |name: &str, source: &str| Draft::check(name, source).unwrap_err().into_reason();
    assert_eq!(said("", ""), "give the app a name");
    assert_eq!(
        said(&"č".repeat(61), ""),
        "the name is longer than 60 characters"
    );
    assert_eq!(said("a\nb", ""), "the name has a control character in it");
    let large = "x".repeat(Limit::SourceBytes.size() + 1);
    assert_eq!(said("Notes", &large), "the app is larger than 64 KiB");
    assert_eq!(Draft::check(&"č".repeat(60), &large[1..]), Ok(()));
}

#[test]
fn app_ids_are_the_boxs_own() {
    for good in ["u1", "u24", "u1234567890123456789"] {
        assert!(Name::new(good).is_app_id(), "{good}");
    }
    for bad in ["", "u", "1", "u1a", "u../x", "u12345678901234567890"] {
        assert!(!Name::new(bad).is_app_id(), "{bad}");
    }
}
