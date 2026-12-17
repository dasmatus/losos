use super::*;

fn store() -> (tempfile::TempDir, Store) {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    init(&s).unwrap();
    s.ensure_home("ana").unwrap();
    (d, s)
}

fn person(s: &Store, owner: &str, name: &str, v: &[f32], file: i64) -> i64 {
    s.with_db(|db| {
        db.execute(
            "INSERT INTO photo_people (owner, name, centroid) VALUES (?1, ?2, ?3)",
            params![owner, name, faces::to_blob(v)],
        )?;
        let id = db.last_insert_rowid();
        db.execute(
            "INSERT INTO photo_faces (owner, file_id, x, y, w, h, score, embedding, person) \
             VALUES (?1, ?2, 0.1, 0.1, 0.2, 0.2, 0.9, ?3, ?4)",
            params![owner, file, faces::to_blob(v), id],
        )?;
        Ok(id)
    })
    .unwrap()
}

#[test]
fn the_same_name_makes_two_people_one() {
    let (_d, s) = store();
    let a = person(&s, "ana", "", &[1.0, 0.0], 1);
    let b = person(&s, "ana", "Bea", &[0.0, 1.0], 2);
    assert_eq!(name_person(&s, "ana", a, "  bea ").unwrap(), b);
    let (people, on_b, name): (i64, i64, String) = s
        .with_db(|db| {
            Ok((
                db.query_row("SELECT COUNT(*) FROM photo_people", [], |r| r.get(0))?,
                db.query_row(
                    "SELECT COUNT(*) FROM photo_faces WHERE person = ?1",
                    [b],
                    |r| r.get(0),
                )?,
                db.query_row("SELECT name FROM photo_people WHERE id = ?1", [b], |r| {
                    r.get(0)
                })?,
            ))
        })
        .unwrap();
    assert_eq!((people, on_b, name.as_str()), (1, 2, "Bea"));
}

#[test]
fn nobody_names_another_persons_people() {
    let (_d, s) = store();
    let a = person(&s, "ana", "", &[1.0, 0.0], 1);
    assert!(matches!(
        name_person(&s, "eve", a, "Mallory"),
        Err(StoreError::NotFound)
    ));
    assert!(matches!(
        name_person(&s, "ana", a, &"x".repeat(81)),
        Err(StoreError::BadName)
    ));
    assert_eq!(name_person(&s, "ana", a, "Ana\u{7}").unwrap(), a);
}

#[test]
fn a_face_is_cut_square_inside_the_picture() {
    let d = tempfile::tempdir().unwrap();
    let src = d.path().join("a.png");
    image::RgbImage::from_pixel(400, 300, image::Rgb([200, 10, 10]))
        .save(&src)
        .unwrap();
    // A face at the very edge still gives a whole square.
    let jpg = cut_face(&src, [0.9, 0.0, 0.1, 0.2]).unwrap();
    let back = image::load_from_memory(&jpg).unwrap();
    assert_eq!((back.width(), back.height()), (FACE_SIDE, FACE_SIDE));
}
