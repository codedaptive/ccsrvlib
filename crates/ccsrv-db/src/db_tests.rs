//! The database's promises: create and reopen, a newer schema refused, read-only never creates, writes commit or
//! roll back whole.

use super::{Db, DbError, OpenMode};
use ::ccsrv_testkit::TempDir;
use persistence_kit::{ColumnDeclaration, SchemaDeclaration, StoragePredicate, TableDeclaration, TypedValue};
use std::collections::BTreeMap;

fn schema(version: i32) -> SchemaDeclaration {
    let table = TableDeclaration::new(
        "notes",
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("body")],
        vec!["id".into()],
    );
    SchemaDeclaration::new("ccsrv-db-test", version, vec![table])
}

fn note(id: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([("id".to_string(), TypedValue::Text(id.into())), ("body".to_string(), TypedValue::Text("b".into()))])
}

#[test]
fn a_database_is_created_written_whole_and_reopened() {
    let tmp = TempDir::new("db-create");
    let path = tmp.join("state/t.db");
    assert_eq!(Db::open(&path, &schema(1), OpenMode::ReadOnly).err(), Some(DbError::Missing(path.clone())));
    assert!(!path.exists());
    let db = Db::open(&path, &schema(1), OpenMode::Write).unwrap();
    db.write(|rows| rows.insert("notes", note("a")).map(|_| ()).map_err(Db::kit)).unwrap();
    let failed: Result<(), DbError> = db.write(|rows| {
        rows.insert("notes", note("b")).map_err(Db::kit)?;
        Err(DbError::Backend("stop".into()))
    });
    assert_eq!(failed, Err(DbError::Backend("stop".into())));
    let count = |db: &Db| db.read(|rows| rows.count("notes", None::<&StoragePredicate>).map_err(Db::kit)).unwrap();
    assert_eq!(count(&db), 1);
    drop(db);
    let reader = Db::open(&path, &schema(1), OpenMode::ReadOnly).unwrap();
    assert_eq!(count(&reader), 1);
}

#[test]
fn a_newer_schema_is_refused_and_an_older_one_is_not_read() {
    let tmp = TempDir::new("db-versions");
    let path = tmp.join("t.db");
    drop(Db::open(&path, &schema(2), OpenMode::Write).unwrap());
    assert!(matches!(Db::open(&path, &schema(1), OpenMode::Write), Err(DbError::Newer { found: 2, ours: 1, .. })));
    assert!(matches!(Db::open(&path, &schema(3), OpenMode::ReadOnly), Err(DbError::Older { found: 2, ours: 3, .. })));
}

#[test]
fn vacuum_gives_deleted_rows_bytes_back_to_the_disk() {
    let tmp = TempDir::new("db-vacuum");
    let path = tmp.join("t.db");
    let bytes = |path: &std::path::Path| {
        let size = |p: std::path::PathBuf| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
        size(path.to_path_buf()) + size(path.with_extension("db-wal"))
    };
    let db = Db::open(&path, &schema(1), OpenMode::Write).unwrap();
    db.write(|rows| {
        for i in 0..200 {
            let body = TypedValue::Text("x".repeat(8192));
            let row = BTreeMap::from([("id".to_string(), TypedValue::Text(format!("n{i}"))), ("body".to_string(), body)]);
            rows.insert("notes", row).map_err(Db::kit)?;
        }
        Ok(())
    })
    .unwrap();
    db.write(|rows| rows.delete("notes", &StoragePredicate::IsTrue).map(|_| ()).map_err(Db::kit)).unwrap();
    assert!(bytes(&path) > 1_600_000);
    db.vacuum().unwrap();
    assert!(bytes(&path) < 200_000);
    assert_eq!(std::fs::metadata(path.with_extension("db-wal")).map(|m| m.len()).unwrap_or(0), 0);
}

#[test]
fn simultaneous_first_opens_all_succeed() {
    let tmp = TempDir::new("db-first-open");
    let path = tmp.join("state/t.db");
    let opens: Vec<_> = (0..8)
        .map(|_| {
            let path = path.clone();
            std::thread::spawn(move || Db::open(&path, &schema(1), OpenMode::Write).map(|_| ()))
        })
        .collect();
    for open in opens {
        assert_eq!(open.join().unwrap(), Ok(()));
    }
}
