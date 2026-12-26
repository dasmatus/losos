use super::*;

fn operation(field: &str) -> Operation {
    let text = include_str!("../tests/box.graphql");
    let nested = "extend type Query { folder: Folder! @route(is: \"GET /api/folder\") }
        type Folder { name: String! inside: [Folder!]! }";
    let operations = Operations::parse(&format!("{text}\n{nested}")).unwrap();
    operations.get(field).cloned().unwrap()
}

#[test]
fn a_document_asks_for_everything_the_field_answers() {
    let read = operation("job");
    assert!(read.reads);
    assert_eq!(
        read.document,
        "query($id: String!, $from: Int) { job(id: $id, from: $from) \
         { mode free disks { name extra } } }"
    );
    let written = operation("save");
    assert!(!written.reads);
    assert_eq!(
        written.document,
        "mutation($input: SaveInput!) { save(input: $input) \
         { mode free disks { name extra } } }"
    );
}

#[test]
fn a_type_inside_itself_is_asked_for_four_levels_deep() {
    let document = operation("folder").document;
    assert_eq!(document.matches("name").count(), 4, "{document}");
    assert_eq!(document.matches("inside").count(), 3, "{document}");
}

#[test]
fn the_arguments_are_a_json_schema() {
    assert_eq!(
        operation("job").arguments,
        json!({ "type": "object", "additionalProperties": false, "required": ["id"],
            "properties": { "id": { "type": "string" }, "from": { "type": "integer" } } })
    );
    let input = &operation("save").arguments["properties"]["input"];
    assert_eq!(input["required"], json!(["name"]));
    assert_eq!(input["properties"]["size"], json!({ "type": "integer" }));
}
