use super::*;
use crate::cloud::convert::Signed;
use crate::cloud::util::now;

/// A board as it comes in from elsewhere, written in one transaction.
#[derive(Debug, Clone, Default)]
struct NewBoard {
    pub title: String,
    pub color: Option<String>,
    pub owner: String,
    pub archived: bool,
    pub updated: Option<i64>,
    /// (login, edit, share, manage)
    pub members: Vec<(String, bool, bool, bool)>,
    pub labels: Vec<(String, Option<String>)>,
    pub columns: Vec<NewColumn>,
}

#[derive(Debug, Clone, Default)]
struct NewColumn {
    pub title: String,
    pub cards: Vec<NewCard>,
}

#[derive(Debug, Clone, Default)]
struct NewCard {
    pub title: String,
    pub description: String,
    pub due: Option<i64>,
    pub archived: bool,
    pub done_at: Option<i64>,
    pub created: Option<i64>,
    pub updated: Option<i64>,
    /// Indexes into [`NewBoard::labels`].
    pub labels: Vec<usize>,
    pub assignees: Vec<String>,
    /// (author, body, created)
    pub comments: Vec<(String, String, i64)>,
}

fn insert(store: &Store, b: &NewBoard) -> Result<i64> {
    let t = now();
    store.with_db(|db| {
        let tx = crate::cloud::tables::Tables::begin(db)?;
        tx.execute(
            "INSERT INTO board (title, color, owner, archived, created, updated) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![b.title, b.color, b.owner, b.archived, t, b.updated.unwrap_or(t)],
        )?;
        let board = tx.last_insert_rowid();
        for (login, edit, share, manage) in &b.members {
            if *login == b.owner {
                continue;
            }
            tx.execute(
                "INSERT OR REPLACE INTO board_member (board_id, login, can_edit, can_share, can_manage)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![board, login, edit, share, manage],
            )?;
        }
        let mut label_ids = Vec::new();
        for (name, color) in &b.labels {
            tx.execute(
                "INSERT INTO board_label (board_id, name, color) VALUES (?1, ?2, ?3)",
                params![board, name, color],
            )?;
            label_ids.push(tx.last_insert_rowid());
        }
        for (ci, col) in b.columns.iter().enumerate() {
            tx.execute(
                "INSERT INTO board_column (board_id, title, position) VALUES (?1, ?2, ?3)",
                params![board, col.title, ci.signed()],
            )?;
            let column = tx.last_insert_rowid();
            for (pi, c) in col.cards.iter().enumerate() {
                tx.execute(
                    "INSERT INTO card (board_id, column_id, position, title, description, due, archived, created, updated, done_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                    params![
                        board,
                        column,
                        pi.signed(),
                        c.title,
                        c.description,
                        c.due,
                        c.archived,
                        c.created.unwrap_or(t),
                        c.updated.unwrap_or(t),
                        c.done_at
                    ],
                )?;
                let card = tx.last_insert_rowid();
                for li in &c.labels {
                    if let Some(id) = label_ids.get(*li) {
                        tx.execute(
                            "INSERT OR IGNORE INTO card_label (card_id, label_id) VALUES (?1, ?2)",
                            params![card, id],
                        )?;
                    }
                }
                for a in &c.assignees {
                    tx.execute(
                        "INSERT OR IGNORE INTO card_assignee (card_id, login) VALUES (?1, ?2)",
                        params![card, a],
                    )?;
                }
                for (author, body, created) in &c.comments {
                    tx.execute(
                        "INSERT INTO card_comment (card_id, author, body, created) VALUES (?1, ?2, ?3, ?4)",
                        params![card, author, body, created],
                    )?;
                }
            }
        }
        tx.commit()?;
        Ok(board)
    })
}

/// How many boards and cards a person owns.
fn counts(store: &Store, owner: &str) -> Result<(i64, i64)> {
    store.with_db(|db| {
        let boards: i64 = db.query_row(
            "SELECT COUNT(*) FROM board WHERE owner = ?1",
            params![owner],
            |r| r.get(0),
        )?;
        let cards: i64 = db.query_row(
            "SELECT COUNT(*) FROM card WHERE board_id IN (SELECT id FROM board WHERE owner = ?1)",
            params![owner],
            |r| r.get(0),
        )?;
        Ok((boards, cards))
    })
}

#[test]
fn a_board_goes_in_whole_and_comes_back_for_its_people_only() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    init(&store).unwrap();
    let id = insert(
        &store,
        &NewBoard {
            title: "Garden shed".into(),
            owner: "alice".into(),
            members: vec![("bob".into(), true, false, false)],
            labels: vec![("Wood".into(), Some("31CC7C".into()))],
            columns: vec![
                NewColumn {
                    title: "To do".into(),
                    cards: vec![NewCard {
                        title: "Buy boards".into(),
                        labels: vec![0],
                        assignees: vec!["bob".into()],
                        comments: vec![("alice".into(), "48 of them".into(), 5)],
                        ..Default::default()
                    }],
                },
                NewColumn {
                    title: "Done".into(),
                    cards: vec![],
                },
            ],
            ..Default::default()
        },
    )
    .unwrap();
    let full = get(&store, "bob", id).unwrap();
    assert_eq!(full.columns.len(), 2);
    let card = &full.columns[0].cards[0];
    assert_eq!(card.labels, vec!["Wood".to_owned()]);
    assert_eq!(card.assignees, vec!["bob".to_owned()]);
    assert_eq!(card.comments[0].body, "48 of them");
    assert_eq!(full.members, vec!["bob".to_owned()]);
    assert!(matches!(get(&store, "eve", id), Err(StoreError::NotFound)));
    assert_eq!(counts(&store, "alice").unwrap(), (1, 1));
}
