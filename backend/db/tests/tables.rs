//! The calls a service makes, on tables in memory.

use losos_db::{params, Connection, Error, OptionalExtension, Value};

struct Shop;

impl Shop {
    fn open() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        connection.pragma_update("foreign_keys", "ON").unwrap();
        connection
            .execute_batch(
                "CREATE TABLE owner (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE);
                 CREATE TABLE item (id INTEGER PRIMARY KEY,
                   owner INTEGER NOT NULL REFERENCES owner(id) ON DELETE CASCADE, size REAL);",
            )
            .unwrap();
        connection
    }

    fn count(connection: &Connection, table: &str) -> i64 {
        let sql = format!("SELECT count(*) FROM {table}");
        connection.query_row(&sql, [], |row| row.get(0)).unwrap()
    }
}

#[test]
fn a_rule_that_refuses_says_which() {
    let shop = Shop::open();
    let add = "INSERT INTO owner (name) VALUES (?1)";
    assert_eq!(shop.execute(add, ["ann"]).unwrap(), 1);
    assert_eq!(shop.last_insert_rowid(), 1);
    assert!(shop.execute(add, ["ann"]).unwrap_err().is_unique());
    let orphan = shop
        .execute("INSERT INTO item (owner) VALUES (9)", [])
        .unwrap_err();
    assert!(orphan.is_constraint() && !orphan.is_unique());
}

#[test]
fn only_a_committed_transaction_stays() {
    let mut shop = Shop::open();
    let change = shop.transaction().unwrap();
    change
        .execute("INSERT INTO owner (name) VALUES ('ann')", [])
        .unwrap();
    drop(change);
    assert_eq!(Shop::count(&shop, "owner"), 0);
    let change = shop.transaction().unwrap();
    let id: i64 = change
        .query_row(
            "INSERT INTO owner (name) VALUES ('ann') RETURNING id",
            [],
            |row| row.get("id"),
        )
        .unwrap();
    change
        .execute("INSERT INTO item (owner, size) VALUES (?1, ?2)", (id, 2.5))
        .unwrap();
    change.commit().unwrap();
    assert_eq!(Shop::count(&shop, "item"), 1);
    shop.execute("DELETE FROM owner", []).unwrap();
    assert_eq!(Shop::count(&shop, "item"), 0);
}

#[test]
fn values_come_back_as_they_went_in() {
    let shop = Shop::open();
    let bytes = vec![0_u8, 255, 3];
    let row = shop
        .query_row(
            "SELECT ?1, ?2, ?3, ?4, ?5",
            params!["žaba", bytes, true, 1.5_f64, Option::<i64>::None],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Vec<u8>>(1)?,
                    row.get::<_, bool>(2)?,
                    row.get::<_, Value>(3)?,
                    row.get::<_, Option<i64>>(4)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(
        row,
        ("žaba".to_owned(), bytes, true, Value::Real(1.5), None)
    );
}

#[test]
fn a_missing_row_and_a_wrong_type_are_told_apart() {
    let shop = Shop::open();
    let none = shop
        .query_row("SELECT id FROM owner", [], |row| row.get::<_, i64>(0))
        .optional();
    assert_eq!(none.unwrap(), None);
    let wrong = shop
        .query_row("SELECT 'x'", [], |row| row.get::<_, i64>(0))
        .optional();
    assert!(matches!(wrong, Err(Error::Column { .. })));
}

#[test]
fn a_read_left_early_lets_a_write_through() {
    let shop = Shop::open();
    for name in ["ann", "bob", "eve"] {
        shop.execute("INSERT INTO owner (name) VALUES (?1)", [name])
            .unwrap();
    }
    let mut names = shop.prepare("SELECT name FROM owner ORDER BY id").unwrap();
    let first = names
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .next();
    assert_eq!(first.unwrap().unwrap(), "ann");
    shop.execute("DELETE FROM owner WHERE name = 'bob'", [])
        .unwrap();
    assert_eq!(
        names
            .query_map([], |row| row.get::<_, String>(0))
            .unwrap()
            .count(),
        2
    );
}
