use alloc::vec;
use alloc::vec::Vec;

use super::super::patch::Hunk;
use super::{Checks, Piece};

fn piece(patch: &str) -> Piece {
    Piece::cut(&Hunk::parse(patch), 200).remove(0)
}

fn found(file_path: &str, patch: &str) -> Vec<(u32, &'static str)> {
    Checks::leads(file_path, &piece(patch), None)
        .into_iter()
        .map(|l| (l.line, l.check))
        .collect()
}

#[test]
fn sql_built_with_values_is_flagged_and_parameters_are_not() {
    let p = "@@ -1,1 +1,3 @@\n fn a() {\n+    let sql = format!(\"SELECT login FROM users WHERE login LIKE '{prefix}%'\");\n+    conn.execute(\"DELETE FROM users WHERE login = ?1\", params![login])?;\n";
    assert_eq!(found("src/a.rs", p), vec![(2, "sql")]);
    let py = "@@ -1,1 +1,3 @@\n x\n+cur.execute(f\"SELECT * FROM t WHERE id = {id}\")\n+cur.execute(\"SELECT * FROM t WHERE id = %s\", (id,))\n";
    assert_eq!(found("a.py", py), vec![(2, "sql")]);
    let ts = "@@ -1,1 +1,2 @@\n x\n+db.query(`SELECT * FROM t WHERE id = ${id}`);\n";
    assert_eq!(found("a.ts", ts), vec![(2, "sql")]);
    let fine = "@@ -1,1 +1,2 @@\n x\n+println!(\"{count} rows SELECTed from the table\");\n";
    assert_eq!(found("a.rs", fine), [] as [(u32, &str); 0]);
}

#[test]
fn unquoted_variables_given_to_rm_are_flagged_with_the_quoted_line() {
    let p = "@@ -1,1 +1,4 @@\n set -eu\n+for d in $OLD; do\n+  rm -rf $TARGET/$d\n+  rm -rf \"$TARGET/$d\"\n";
    let all = Checks::leads("backup.sh", &piece(p), None);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].line, 3);
    assert!(all[0].message.contains("`$TARGET`, `$d`"));
    assert_eq!(
        all[0].suggestion.as_deref(),
        Some("  rm -rf \"$TARGET/$d\"")
    );
}

#[test]
fn a_shared_default_list_in_python_is_flagged() {
    let p = "@@ -1,1 +1,3 @@\n x\n+def add_tag(name, tags=[]):\n+def other(name, tags=None):\n";
    assert_eq!(found("a.py", p), vec![(2, "mutable-default")]);
}

#[test]
fn a_range_up_to_and_including_a_length_is_flagged() {
    let p = "@@ -1,1 +1,3 @@\n x\n+        for i in 0..=n.min(logins.len()) {\n+        for i in 0..=9 {\n";
    let all = Checks::leads("a.rs", &piece(p), None);
    assert_eq!(all.len(), 1);
    assert_eq!(
        all[0].suggestion.as_deref(),
        Some("        for i in 0..n.min(logins.len()) {")
    );
}

#[test]
fn loose_comparisons_are_flagged_but_null_checks_are_not() {
    let p = "@@ -1,1 +1,4 @@\n x\n+  items.filter((x) => x.id == i.id)\n+  if (a == null) return;\n+  if (a === b) go();\n";
    let all = Checks::leads("a.tsx", &piece(p), None);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].line, 2);
    assert_eq!(
        all[0].suggestion.as_deref(),
        Some("  items.filter((x) => x.id === i.id)")
    );
}

#[test]
fn an_effect_without_dependencies_is_flagged_where_it_closes() {
    let without = "@@ -8,6 +8,6 @@\n   useEffect(() => {\n     let live = true;\n     fetch(url).then(setItems);\n     return () => {\n       live = false;\n     };\n-  }, [url]);\n+  });\n";
    assert_eq!(
        found("list.tsx", without),
        vec![(14, "effect-dependencies")]
    );
    let with =
        "@@ -8,3 +8,4 @@\n   useEffect(() => {\n+    fetch(url).then(setItems);\n   }, [url]);\n";
    assert_eq!(found("list.tsx", with), [] as [(u32, &str); 0]);
    // The effect opens above the diff's context: only the whole file
    // shows it.
    let far = "@@ -18,3 +18,3 @@\n       live = false;\n     };\n-  }, [url]);\n+  });\n";
    assert_eq!(found("list.tsx", far), [] as [(u32, &str); 0]);
    let head = "x\n".repeat(13)
        + "  useEffect(() => {\n    let live = true;\n    fetch(url).then(setItems);\n    return () => {\n      live = false;\n    };\n  });\n";
    let all = Checks::leads("list.tsx", &piece(far), Some(&head));
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].line, 20);
    let multi = "@@ -8,3 +8,6 @@\n   useEffect(() => {\n+    go(a, b);\n   }, [\n+    a,\n+    b,\n+  ]);\n";
    assert_eq!(found("list.tsx", multi), [] as [(u32, &str); 0]);
}

#[test]
fn a_dropped_basename_is_flagged_on_the_join() {
    let p = "@@ -9,4 +9,3 @@\n def save_upload(folder, name, data):\n-    safe = os.path.basename(name)\n-    target = os.path.join(folder, safe)\n+    target = os.path.join(folder, name)\n     with open(target, \"wb\") as f:\n";
    assert_eq!(found("upload.py", p), vec![(10, "path-traversal")]);
}

#[test]
fn keys_written_into_code_are_flagged() {
    let p = "@@ -1,1 +1,2 @@\n x\n+TOKEN = \"ghp_abcdefghijklmnopqrstuvwxyz0123456789\"\n";
    assert_eq!(found("a.py", p), vec![(2, "secret")]);
}

#[test]
fn comments_are_not_code() {
    let p = "@@ -1,1 +1,3 @@\n x\n+# rm -rf $TARGET\n+// x == y\n";
    assert_eq!(found("a.sh", p), [] as [(u32, &str); 0]);
    assert_eq!(found("a.ts", "@@ -1,1 +1,2 @@\n x\n+// x == y\n").len(), 0);
}
