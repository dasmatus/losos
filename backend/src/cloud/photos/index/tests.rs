use super::*;

fn store() -> (tempfile::TempDir, Store) {
    let d = tempfile::tempdir().unwrap();
    let s = Store::open(d.path()).unwrap();
    super::super::init(&s).unwrap();
    s.ensure_home("ana").unwrap();
    (d, s)
}

fn face(s: &Store, file: i64, v: &[f32]) {
    s.with_db(|db| {
        db.execute(
            "INSERT INTO photo_faces (owner, file_id, x, y, w, h, score, embedding) \
             VALUES ('ana', ?1, 0, 0, 0.1, 0.1, 0.9, ?2)",
            params![file, faces::to_blob(&faces::normalised(v.to_vec()))],
        )?;
        Ok(())
    })
    .unwrap();
}

fn groups(s: &Store) -> Vec<Vec<i64>> {
    s.with_db(|db| {
        let mut stmt = db.prepare(
            "SELECT group_concat(file_id) FROM (SELECT file_id, person FROM photo_faces ORDER BY file_id) GROUP BY person ORDER BY min(file_id)",
        )?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        Ok(rows
            .map(|r| r.unwrap().split(',').map(|n| n.parse().unwrap()).collect())
            .collect())
    })
    .unwrap()
}

fn regroup(s: &Store) -> usize {
    s.with_db(|db| {
        let tx = crate::cloud::tables::Tables::begin(db)?;
        let n = group(&tx, "ana")?;
        tx.commit()?;
        Ok(n)
    })
    .unwrap()
}

#[test]
fn faces_close_together_are_one_person() {
    let (_d, s) = store();
    face(&s, 1, &[1.0, 0.1, 0.0]);
    face(&s, 2, &[0.0, 1.0, 0.0]);
    face(&s, 3, &[0.9, 0.2, 0.1]);
    face(&s, 4, &[0.1, 0.9, 0.2]);
    face(&s, 5, &[0.0, 0.0, 1.0]);
    assert_eq!(regroup(&s), 3);
    assert_eq!(groups(&s), vec![vec![1, 3], vec![2, 4], vec![5]]);
    // A later face joins whoever it looks like; the rest stay put.
    face(&s, 6, &[0.95, 0.0, 0.05]);
    assert_eq!(regroup(&s), 3);
    assert_eq!(groups(&s), vec![vec![1, 3, 6], vec![2, 4], vec![5]]);
}

#[test]
fn unnamed_people_who_drift_together_become_one_but_named_ones_never_do() {
    let (_d, s) = store();
    // Far enough apart to start as two, close enough as averages once a
    // face between them arrives.
    face(&s, 1, &[1.0, 0.0, 0.0]);
    face(&s, 2, &[0.45, 0.9, 0.0]);
    assert_eq!(regroup(&s), 2);
    face(&s, 3, &[0.8, 0.6, 0.0]);
    face(&s, 4, &[0.7, 0.7, 0.0]);
    assert_eq!(regroup(&s), 1);

    let (_d, s) = store();
    face(&s, 1, &[1.0, 0.0, 0.0]);
    face(&s, 2, &[0.45, 0.9, 0.0]);
    regroup(&s);
    s.with_db(|db| Ok(db.execute("UPDATE photo_people SET name = 'P' || id", [])?))
        .unwrap();
    face(&s, 3, &[0.8, 0.6, 0.0]);
    face(&s, 4, &[0.7, 0.7, 0.0]);
    assert_eq!(regroup(&s), 2);
}

#[test]
fn a_pass_reads_tags_and_forgets_deleted_pictures() {
    let (_d, s) = store();
    let png = {
        let mut out = std::io::Cursor::new(Vec::new());
        image::RgbImage::from_pixel(30, 20, image::Rgb([1, 2, 3]))
            .write_to(&mut out, image::ImageFormat::Png)
            .unwrap();
        out.into_inner()
    };
    s.write_bytes("ana", "a.png", &png).unwrap();
    s.write_bytes("ana", "b.jpg", b"not a picture").unwrap();
    s.write_bytes("ana", "c.txt", b"text").unwrap();
    let r = run(&s, Faces::Off, &["ana".into()]).unwrap();
    assert_eq!((r.photos, r.broken), (1, 1));
    // Nothing changed, nothing to do.
    assert_eq!(
        run(&s, Faces::Off, &["ana".into()]).unwrap(),
        Report::default()
    );

    let o = super::super::overview(&s, "ana").unwrap();
    assert_eq!(o["index"]["total"], 2);
    assert_eq!(o["index"]["done"], 2);
    assert_eq!(o["index"]["faces"], false);
    let a = o["photos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == "a.png")
        .unwrap();
    assert_eq!(
        (a["width"].as_u64(), a["height"].as_u64()),
        (Some(30), Some(20))
    );

    s.delete("ana", "a.png", None).unwrap();
    run(&s, Faces::Off, &["ana".into()]).unwrap();
    let left: i64 = s
        .with_db(|db| Ok(db.query_row("SELECT COUNT(*) FROM photo_meta", [], |r| r.get(0))?))
        .unwrap();
    assert_eq!(left, 1);
}
