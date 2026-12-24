use ccsrv_db::persistence_kit::{ColumnDeclaration, InstallKeyBackup, SchemaDeclaration, TableDeclaration, TypedValue};
use ccsrv_db::{Db, DbOptions, OpenMode, ProductName};
use ccsrv_testkit::TempDir;
use std::collections::BTreeMap;

#[test]
fn backup_override() {
    let tmp = TempDir::new("backup-override");
    let folder = tmp.join("db");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("db.key"), [7u8; 32]).unwrap();
    let schema = SchemaDeclaration::new(
        "backup-test", 1,
        vec![TableDeclaration::new("notes", vec![ColumnDeclaration::text("id")], vec!["id".into()])],
    );
    let options = DbOptions::new(ProductName::new("alpha").unwrap())
        .with_install_key_backup(InstallKeyBackup::Directory(tmp.join("chosen-backup")));
    let path = folder.join("state.db");
    let db = Db::open(&path, &schema, OpenMode::Write, &options).unwrap();
    db.write(|rows| rows.insert("notes", BTreeMap::from([("id".into(), TypedValue::Text("saved".into()))]))
        .map(|_| ()).map_err(Db::kit)).unwrap();
    drop(db);
    let db = Db::open(&path, &schema, OpenMode::Write, &options).unwrap();
    db.read(|rows| {
        let found = rows.query("notes", None, &[], None, None).map_err(Db::kit)?;
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].get("id"), Some(&TypedValue::Text("saved".into())));
        Ok(())
    }).unwrap();
    drop(db);
    assert_eq!(std::fs::read_dir(tmp.join("chosen-backup")).unwrap().count(), 1);
    let mut names: Vec<_> = std::fs::read_dir(&tmp.path).unwrap().map(|e| e.unwrap().file_name()).collect();
    names.sort();
    assert_eq!(names, ["chosen-backup", "db"]);
    assert!(!folder.join(".alpha-key-backup").exists());
    assert!(!tmp.join("chosen-backup/.alpha-key-backup").exists());
}
