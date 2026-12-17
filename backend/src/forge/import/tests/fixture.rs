use super::super::super::db::forgejo_token_hash;
use super::*;
use serde_json::json;

pub(super) fn write(dir: &Path, table: &str, rows: &Value) {
    std::fs::create_dir_all(dir.join("tables")).unwrap();
    std::fs::write(
        dir.join("tables").join(format!("{table}.json")),
        rows.to_string(),
    )
    .unwrap();
}

pub(super) fn fixture() -> (assert_fs::TempDir, assert_fs::TempDir) {
    let state = assert_fs::TempDir::new().unwrap();
    let from = assert_fs::TempDir::new().unwrap();
    std::fs::create_dir_all(state.path().join("repositories/matus/notes.git")).unwrap();
    std::fs::create_dir_all(state.path().join("repositories/team/site.git")).unwrap();
    // What Forgejo leaves in every repository's hooks.
    let hooks = state.path().join("repositories/matus/notes.git/hooks");
    std::fs::create_dir_all(hooks.join("pre-receive.d")).unwrap();
    std::fs::write(hooks.join("pre-receive"), "#!/usr/bin/env bash\n").unwrap();
    std::fs::write(hooks.join("pre-receive.d/gitea"), "#!/usr/bin/env bash\n").unwrap();
    std::fs::write(hooks.join("update.sample"), "").unwrap();
    let f = from.path();
    accounts(f);
    records(f);
    (state, from)
}

/// Accounts, repositories, collaborators, tokens and labels.
fn accounts(f: &Path) {
    // Postgres's shapes: booleans as booleans.
    write(
        f,
        "user",
        &json!([
            {"id": 1, "name": "Matus", "full_name": "Matus K", "email": "m@box.local",
             "is_admin": true, "type": 0, "created_unix": 1_760_000_000},
            {"id": 2, "name": "eva", "full_name": "", "email": "eva@box.local",
             "is_admin": false, "type": 0, "created_unix": 1_760_000_000},
            {"id": 3, "name": "team", "type": 1, "visibility": 1, "created_unix": 1_760_000_000},
            {"id": 4, "name": "forgejo-actions", "type": 4}
        ]),
    );
    write(f, "org_user", &json!([{"id": 1, "uid": 2, "org_id": 3}]));
    write(
        f,
        "repository",
        &json!([
            {"id": 10, "owner_id": 1, "owner_name": "Matus", "name": "notes",
             "description": "My notes", "is_private": true, "default_branch": "main",
             "created_unix": 1_760_000_100, "updated_unix": 1_760_000_200, "fork_id": 0},
            {"id": 11, "owner_id": 3, "owner_name": "team", "name": "site",
             "is_private": false, "default_branch": "trunk", "fork_id": 0},
            {"id": 12, "owner_id": 1, "owner_name": "Matus", "name": "gone",
             "is_private": true, "default_branch": "main", "fork_id": 0}
        ]),
    );
    write(
        f,
        "collaboration",
        &json!([{"id": 1, "repo_id": 10, "user_id": 2, "mode": 1}]),
    );
    let salt = "s4lt";
    let value = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1234abcd";
    write(
        f,
        "access_token",
        &json!([
            {"id": 5, "uid": 1, "name": "laptop", "token_hash": forgejo_token_hash(value, salt),
             "token_salt": salt, "token_last_eight": "1234abcd",
             "scope": "write:repository,read:user,read:package", "created_unix": 1_760_000_300},
            {"id": 6, "uid": 1, "name": "packages", "token_hash": "x", "token_salt": "y",
             "token_last_eight": "00000000", "scope": "write:package"}
        ]),
    );
    write(
        f,
        "label",
        &json!([
            {"id": 7, "repo_id": 10, "org_id": 0, "name": "bug", "color": "#ee0701", "description": ""}
        ]),
    );
}

/// Issues, pull requests, comments, labels on issues and attachments.
fn records(f: &Path) {
    // SQLite's shapes: booleans as numbers.
    write(
        f,
        "issue",
        &json!([
            {"id": 20, "repo_id": 10, "index": 1, "poster_id": 1, "name": "Fix the backup script",
             "content": "It stops at 3 a.m.", "is_closed": 0, "is_pull": 0,
             "created_unix": 1_760_001_000, "updated_unix": 1_760_001_100, "closed_unix": 0},
            {"id": 21, "repo_id": 10, "index": 2, "poster_id": 99, "original_author": "old-eva",
             "name": "Faster backups", "content": "", "is_closed": 1, "is_pull": 1,
             "created_unix": 1_760_002_000, "updated_unix": 1_760_002_100, "closed_unix": 1_760_002_200}
        ]),
    );
    write(
        f,
        "pull_request",
        &json!([
            {"id": 1, "issue_id": 21, "head_repo_id": 10, "base_repo_id": 10,
             "head_branch": "fast", "base_branch": "main", "has_merged": 1,
             "merged_commit_id": "abc123"}
        ]),
    );
    write(
        f,
        "comment",
        &json!([
            {"id": 30, "type": 0, "poster_id": 2, "issue_id": 20, "content": "Seen it too.",
             "created_unix": 1_760_001_500, "updated_unix": 1_760_001_500},
            {"id": 31, "type": 2, "poster_id": 1, "issue_id": 21, "content": ""},
            {"id": 32, "type": 21, "poster_id": 1, "issue_id": 21, "content": "Why sleep?",
             "tree_path": "backup.sh", "line": -12}
        ]),
    );
    write(
        f,
        "issue_label",
        &json!([{"id": 1, "issue_id": 20, "label_id": 7}]),
    );
    write(
        f,
        "issue_assignees",
        &json!([{"id": 1, "issue_id": 20, "assignee_id": 2}]),
    );
    write(
        f,
        "attachment",
        &json!([
            {"id": 1, "uuid": "ab12cd34-0000-4000-8000-000000000001", "issue_id": 20,
             "comment_id": 0, "release_id": 0, "name": "log.txt", "size": 5},
            {"id": 2, "uuid": "ff12cd34-0000-4000-8000-000000000002", "issue_id": 0,
             "comment_id": 0, "release_id": 3, "name": "v1.tar.gz", "size": 9}
        ]),
    );
    let a = f.join("attachments/a/b");
    std::fs::create_dir_all(&a).unwrap();
    std::fs::write(a.join("ab12cd34-0000-4000-8000-000000000001"), "hello").unwrap();
    write(f, "milestone", &json!([{"id": 1}]));
}
