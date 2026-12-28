use super::*;
use crate::tui::toggle::Toggle;
use serde_json::json;

mod changing;
mod kinds;
mod listing;
mod lists;
mod refused;
mod unavailable;

fn settings() -> Settings {
    Settings::build()
        .sharing_my_storage(Toggle::On)
        .host_name("mattbox".into())
        .gpu_enable(Toggle::Off)
        .proxy_enable(Toggle::Off)
        .cluster_enable(Toggle::On)
        .share_compute(Toggle::On)
        .compute_window_start("23:00".into())
        .compute_window_end("07:00".into())
        .hardening_malloc(Toggle::Off)
        .hardening_nosmt(Toggle::Off)
        .hardening_usbguard(Toggle::On)
        .done()
}

/// A small document in the shape `nix/options-doc.nix` + `join` produce.
fn options() -> Value {
    json!({
        "available": true,
        "version": 1,
        "options": [
            {"name":"cloud.trashDays","group":"cloud","editor":{"kind":"int","min":1,"max":365},
             "nixType":"integer","description":"days in trash","default":90,"defaultText":"90",
             "current":90,"danger":false,"fixed":null,"readOnly":false,"set":null},
            {"name":"hostName","group":"general","editor":{"kind":"str"},"nixType":"string",
             "description":"The box's name.","default":"mattbox","defaultText":"\"mattbox\"",
             "current":"mattbox","danger":true,"fixed":null,"readOnly":false,"set":null},
            {"name":"gpu.enable","group":"gpu","editor":{"kind":"bool"},"nixType":"boolean",
             "default":false,"current":false,"danger":false,"fixed":null,"readOnly":false,"set":null},
            {"name":"cluster.computeWindow.start","group":"cluster","editor":{"kind":"str"},
             "nixType":"string","default":"23:00","current":"23:00","danger":true,
             "fixed":null,"readOnly":false,"set":null},
            {"name":"repos.site.defaultPrivate","group":"repos",
             "editor":{"kind":"enum","values":["last","private","public"]},"nixType":"one of",
             "default":"last","current":"last","danger":false,"fixed":null,"readOnly":false,"set":null},
            {"name":"cache.substituters","group":"cache","editor":{"kind":"list"},"nixType":"list",
             "default":[],"current":[],"danger":false,"fixed":null,"readOnly":false,"set":null},
            {"name":"cluster.idleLoadThreshold","group":"cluster","editor":{"kind":"float"},
             "nixType":"float","default":0.25,"current":0.25,"danger":true,"fixed":null,
             "readOnly":false,"set":null},
            {"name":"tls.certFile","group":"tls","editor":{"kind":"nullable","inner":{"kind":"str"}},
             "nixType":"null or string","default":null,"current":null,"danger":false,
             "fixed":null,"readOnly":false,"set":null},
            {"name":"hiddenThing","group":"general","editor":{"kind":"bool"},"nixType":"boolean",
             "default":false,"current":false,"danger":false,"fixed":null,"readOnly":false,
             "set":null,"hidden":true},
            {"name":"tpm.enable","group":"tpm","editor":{"kind":"bool"},"nixType":"boolean",
             "default":true,"current":true,"danger":false,"fixed":"installer","readOnly":true,"set":null},
            {"name":"readOnlyThing","group":"general","editor":{"kind":"bool"},"nixType":"boolean",
             "default":true,"current":true,"danger":false,"fixed":null,"readOnly":true,"set":null},
            {"name":"backend.package","group":"backend","editor":{"kind":"opaque","reason":"package"},
             "nixType":"package","default":null,"current":null,"danger":true,"fixed":null,
             "readOnly":true,"set":null},
            {"name":"secretThing","group":"general","editor":{"kind":"str"},"nixType":"string",
             "default":"","current":"","danger":false,"fixed":null,"readOnly":false,"set":"\"x\"",
             "hidden":true}
        ],
        "stray": []
    })
}
