//! The database's promises: create and reopen, a newer schema refused, read-only never creates, writes commit or
//! roll back whole.

use super::{Db, DbError, DbOptions, OpenMode, ProductName};
use ::ccsrv_testkit::TempDir;
use persistence_kit::{
    ColumnDeclaration, InstallKeyBackup, SchemaDeclaration, StoragePredicate, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;

fn options(tmp: &TempDir) -> DbOptions {
    DbOptions::new(ProductName::new("ccsrv-db-test").unwrap())
        .with_install_key_backup(InstallKeyBackup::Directory(tmp.join("key-backup")))
}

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

fn schema_with_extra(include_extra: bool) -> SchemaDeclaration {
    let mut tables = vec![TableDeclaration::new(
        "notes",
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::bool_col("active")],
        vec!["id".into()],
    )];
    if include_extra {
        tables.push(TableDeclaration::new("extra", vec![ColumnDeclaration::text("id")], vec!["id".into()]));
    }
    SchemaDeclaration::new("ccsrv-db-test", 1, tables)
}

#[test]
fn a_read_only_open_writes_nothing_and_reads_a_missing_table_as_empty() {
    let tmp = TempDir::new("db-read-only-missing-table");
    let path = tmp.join("t.db");
    let db = Db::open(&path, &schema_with_extra(false), OpenMode::Write, &options(&tmp)).unwrap();
    db.write(|rows| {
        let note = BTreeMap::from([
            ("id".to_string(), TypedValue::Text("note-1".into())),
            ("active".to_string(), TypedValue::Bool(true)),
        ]);
        rows.insert("notes", note).map(|_| ()).map_err(Db::kit)
    }).unwrap();
    drop(db);
    let listing = || {
        let mut names: Vec<String> = std::fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| !name.ends_with("-wal") && !name.ends_with("-shm"))
            .collect();
        names.sort();
        names
    };
    let before = std::fs::read(&path).unwrap();
    let listed = listing();

    let db = Db::open(&path, &schema_with_extra(true), OpenMode::ReadOnly, &options(&tmp)).unwrap();
    db.read(|rows| {
        assert_eq!(rows.count("extra", None).map_err(Db::kit)?, 0);
        assert!(rows.query("extra", None, &[], None, None).map_err(Db::kit)?.is_empty());
        assert!(rows.query_projected("extra", &["id"], None, &[], None, None).map_err(Db::kit)?.is_empty());
        let (found, skipped) = rows.query_skip_corrupt("extra", None, &[], None, None).map_err(Db::kit)?;
        assert_eq!((found.len(), skipped), (0, 0));
        let projected = rows.query_projected_skip_corrupt("extra", &["id"], None, &[], None, None);
        let (found, skipped) = projected.map_err(Db::kit)?;
        assert_eq!((found.len(), skipped), (0, 0));
        let notes = rows.query("notes", None, &[], None, None).map_err(Db::kit)?;
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].get("id"), Some(&TypedValue::Text("note-1".into())));
        assert_eq!(notes[0].get("active"), Some(&TypedValue::Bool(true)));
        Ok(())
    }).unwrap();
    let note = BTreeMap::from([
        ("id".to_string(), TypedValue::Text("note-2".into())),
        ("active".to_string(), TypedValue::Bool(false)),
    ]);
    assert!(db.write(|rows| rows.insert("notes", note).map(|_| ()).map_err(Db::kit)).is_err());
    assert!(db.vacuum().is_err());
    drop(db);
    assert_eq!(listing(), listed);
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

#[test]
fn a_write_open_creates_a_missing_declared_table() {
    let tmp = TempDir::new("db-write-missing-table");
    let path = tmp.join("t.db");
    drop(Db::open(&path, &schema_with_extra(false), OpenMode::Write, &options(&tmp)).unwrap());
    let db = Db::open(&path, &schema_with_extra(true), OpenMode::Write, &options(&tmp)).unwrap();
    db.write(|rows| {
        rows.insert("extra", BTreeMap::from([("id".to_string(), TypedValue::Text("extra-1".into()))]))
            .map(|_| ())
            .map_err(Db::kit)
    }).unwrap();
    assert_eq!(db.read(|rows| rows.count("extra", None).map_err(Db::kit)).unwrap(), 1);
    drop(db);
    let db = Db::open(&path, &schema_with_extra(true), OpenMode::ReadOnly, &options(&tmp)).unwrap();
    assert_eq!(db.read(|rows| rows.count("extra", None).map_err(Db::kit)).unwrap(), 1);
}

#[test]
fn a_database_is_created_written_whole_and_reopened() {
    let tmp = TempDir::new("db-create");
    let path = tmp.join("state/t.db");
    assert_eq!(Db::open(&path, &schema(1), OpenMode::ReadOnly, &options(&tmp)).err(), Some(DbError::Missing(path.clone())));
    assert!(!path.exists());
    let db = Db::open(&path, &schema(1), OpenMode::Write, &options(&tmp)).unwrap();
    db.write(|rows| rows.insert("notes", note("a")).map(|_| ()).map_err(Db::kit)).unwrap();
    let failed: Result<(), DbError> = db.write(|rows| {
        rows.insert("notes", note("b")).map_err(Db::kit)?;
        Err(DbError::Backend("stop".into()))
    });
    assert_eq!(failed, Err(DbError::Backend("stop".into())));
    let count = |db: &Db| db.read(|rows| rows.count("notes", None::<&StoragePredicate>).map_err(Db::kit)).unwrap();
    assert_eq!(count(&db), 1);
    drop(db);
    let reader = Db::open(&path, &schema(1), OpenMode::ReadOnly, &options(&tmp)).unwrap();
    assert_eq!(count(&reader), 1);
}

#[test]
fn a_newer_schema_is_refused_and_an_older_one_is_not_read() {
    let tmp = TempDir::new("db-versions");
    let path = tmp.join("t.db");
    drop(Db::open(&path, &schema(2), OpenMode::Write, &options(&tmp)).unwrap());
    assert!(matches!(Db::open(&path, &schema(1), OpenMode::Write, &options(&tmp)), Err(DbError::Newer { found: 2, ours: 1, .. })));
    assert!(matches!(Db::open(&path, &schema(3), OpenMode::ReadOnly, &options(&tmp)), Err(DbError::Older { found: 2, ours: 3, .. })));
}

#[test]
fn vacuum_gives_deleted_rows_bytes_back_to_the_disk() {
    let tmp = TempDir::new("db-vacuum");
    let path = tmp.join("t.db");
    let bytes = |path: &std::path::Path| {
        let size = |p: std::path::PathBuf| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
        size(path.to_path_buf()) + size(path.with_extension("db-wal"))
    };
    let db = Db::open(&path, &schema(1), OpenMode::Write, &options(&tmp)).unwrap();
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
            let options = options(&tmp);
            std::thread::spawn(move || Db::open(&path, &schema(1), OpenMode::Write, &options).map(|_| ()))
        })
        .collect();
    for open in opens {
        assert_eq!(open.join().unwrap(), Ok(()));
    }
}
