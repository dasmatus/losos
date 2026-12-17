//! The options document's first options, as lososd lists them.

use serde_json::{json, Value};

/// The first options of the document, as lososd lists them.
pub(super) fn first() -> Value {
    json!([
      {
        "name": "hostName",
        "group": "general",
        "editor": {
          "kind": "str"
        },
        "nixType": "string",
        "description": "The name this box answers to on the local network.",
        "default": "mattbox",
        "defaultText": "\"mattbox\"",
        "current": "mattbox",
        "danger": true,
        "fixed": null,
        "readOnly": false,
        "set": "\"mattbox\""
      },
      {
        "name": "sharingMyStorage",
        "group": "general",
        "editor": {
          "kind": "bool"
        },
        "nixType": "boolean",
        "description": "Lend spare disk to the mesh.",
        "default": false,
        "defaultText": "false",
        "current": false,
        "danger": false,
        "fixed": null,
        "readOnly": false,
        "set": "false"
      },
      {
        "name": "tpm.enable",
        "group": "tpm",
        "editor": {
          "kind": "bool"
        },
        "nixType": "boolean",
        "description": "Unlock the encrypted disk with the TPM.",
        "default": true,
        "defaultText": "true",
        "current": true,
        "danger": true,
        "fixed": "installer",
        "readOnly": true,
        "set": null
      },
      {
        "name": "cloud.trashDays",
        "group": "cloud",
        "editor": {
          "kind": "int",
          "min": 1,
          "max": 365
        },
        "nixType": "integer between 1 and 365 (both inclusive)",
        "description": "How many days a deleted file stays in LosOS Cloud's trash before it is deleted for good.",
        "default": 30,
        "defaultText": "30",
        "current": 14,
        "danger": false,
        "fixed": null,
        "readOnly": false,
        "set": "14"
      },
      {
        "name": "ai.disable",
        "group": "ai",
        "editor": { "kind": "bool" },
        "nixType": "boolean",
        "description": "Turn off every AI feature on this box.",
        "default": true,
        "defaultText": "true",
        "current": true,
        "danger": false,
        "fixed": null,
        "readOnly": false,
        "set": null
      }
    ])
}

/// The middle of the options.
pub(super) fn second() -> Value {
    json!([
      {
        "name": "ai.office.enable",
        "group": "ai",
        "editor": { "kind": "bool" },
        "nixType": "boolean",
        "description": "Ask AI in LosOS Office.",
        "default": true,
        "defaultText": "true",
        "current": true,
        "danger": false,
        "fixed": null,
        "readOnly": false,
        "set": null
      },
      {
        "name": "assistant.enable",
        "group": "assistant",
        "editor": { "kind": "bool" },
        "nixType": "boolean",
        "description": "Ask AI in the other apps. Experimental.",
        "default": false,
        "defaultText": "false",
        "current": false,
        "danger": false,
        "fixed": null,
        "readOnly": false,
        "set": null
      },
      {
        "name": "builder.enable",
        "group": "builder",
        "editor": { "kind": "bool" },
        "nixType": "boolean",
        "description": "Build with AI. Experimental.",
        "default": false,
        "defaultText": "false",
        "current": false,
        "danger": false,
        "fixed": null,
        "readOnly": false,
        "set": null
      },
      {
        "name": "tag.enable",
        "group": "tag",
        "editor": { "kind": "bool" },
        "nixType": "boolean",
        "description": "LosOS Tag. Experimental.",
        "default": false,
        "defaultText": "false",
        "current": false,
        "danger": false,
        "fixed": null,
        "readOnly": false,
        "set": null
      },
      {
        "name": "ai.review.enable",
        "group": "ai",
        "editor": { "kind": "bool" },
        "nixType": "boolean",
        "description": "LosOS Reviewer. Experimental.",
        "default": false,
        "defaultText": "false",
        "current": false,
        "danger": false,
        "fixed": null,
        "readOnly": false,
        "set": null
      }
    ])
}
