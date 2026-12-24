use ccsrv_db::persistence_kit::{ColumnDeclaration, InstallKeyBackup, SchemaDeclaration, TableDeclaration, TypedValue};
use ccsrv_db::{Db, DbEncryption, DbError, DbOptions, OpenMode, ProductName};
use ccsrv_testkit::TempDir;
use std::collections::BTreeMap;

fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "off-test", 1,
        vec![TableDeclaration::new("notes", vec![ColumnDeclaration::text("id")], vec!["id".into()])],
    )
}

#[test]
fn encryption_off_creates_and_reopens_plaintext() {
    let tmp = TempDir::new("encryption-off");
    let path = tmp.join("state.db");
    let options = DbOptions::new(ProductName::new("alpha").unwrap()).with_encryption(DbEncryption::Off)
        .with_install_key_backup(InstallKeyBackup::Directory(tmp.join("backup")));
    let db = Db::open(&path, &schema(), OpenMode::Write, &options).unwrap();
    db.write(|rows| rows.insert("notes", BTreeMap::from([("id".into(), TypedValue::Text("saved".into()))]))
        .map(|_| ()).map_err(Db::kit)).unwrap();
    drop(db);
    for mode in [OpenMode::Write, OpenMode::ReadOnly] {
        let db = Db::open(&path, &schema(), mode, &options).unwrap();
        db.read(|rows| {
            let found = rows.query("notes", None, &[], None, None).map_err(Db::kit)?;
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].get("id"), Some(&TypedValue::Text("saved".into())));
            Ok(())
        }).unwrap();
    }
    assert_eq!(&std::fs::read(&path).unwrap()[..16], b"SQLite format 3\0");
    assert!(!tmp.join("db.key").exists());
    assert!(!tmp.join("backup").exists());
    assert!(std::fs::read_dir(&tmp.path).unwrap().all(|e| !e.unwrap().file_type().unwrap().is_dir()));
}

#[test]
fn encryption_off_accepts_empty_file() {
    let tmp = TempDir::new("encryption-off-empty");
    let path = tmp.join("state.db");
    std::fs::write(&path, []).unwrap();
    let options = DbOptions::new(ProductName::new("alpha").unwrap()).with_encryption(DbEncryption::Off)
        .with_install_key_backup(InstallKeyBackup::Directory(tmp.join("backup")));
    drop(Db::open(&path, &schema(), OpenMode::Write, &options).unwrap());
    assert_eq!(&std::fs::read(&path).unwrap()[..16], b"SQLite format 3\0");
    assert!(!tmp.join("db.key").exists());
    assert!(!tmp.join("backup").exists());
}

#[test]
fn encryption_off_refuses_key_or_ciphertext() {
    for encrypted in [false, true] {
        let tmp = TempDir::new("encryption-off-refusal");
        let path = tmp.join("state.db");
        let key = tmp.join("db.key");
        let backup = tmp.join("backup");
        std::fs::write(&key, [7u8; 32]).unwrap();
        if encrypted {
            let options = DbOptions::new(ProductName::new("alpha").unwrap()).with_install_key_backup(InstallKeyBackup::Directory(backup.clone()));
            drop(Db::open(&path, &schema(), OpenMode::Write, &options).unwrap());
            std::fs::remove_file(&key).unwrap();
        }
        let entries = |dir: &std::path::Path| -> Vec<_> {
            let mut result: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name()).collect();
            result.sort();
            result
        };
        let directories = || {
            let mut result: Vec<_> = std::fs::read_dir(&tmp.path).unwrap()
                .map(|e| e.unwrap()).filter(|e| e.file_type().unwrap().is_dir())
                .map(|e| e.file_name()).collect();
            result.sort();
            result
        };
        let before = directories();
        let backup_before = if encrypted { Some(entries(&backup)) } else { None };
        let options = DbOptions::new(ProductName::new("alpha").unwrap()).with_encryption(DbEncryption::Off)
            .with_install_key_backup(InstallKeyBackup::Directory(backup.clone()));
        let error = match Db::open(&path, &schema(), OpenMode::Write, &options) {
            Ok(_) => panic!("Off accepted encrypted={encrypted}"),
            Err(error) => error,
        };
        assert!(matches!(error, DbError::EncryptionOff { .. }), "encrypted={encrypted}: {error}");
        assert!(error.to_string().contains("Off"));
        assert_eq!(directories(), before);
        if encrypted {
            assert!(!key.exists());
            assert_eq!(Some(entries(&backup)), backup_before);
        } else {
            assert_eq!(std::fs::read(&key).unwrap(), [7u8; 32]);
            assert!(!backup.exists());
        }
    }
}

#[cfg(unix)]
#[test]
fn encryption_off_refuses_dangling_key_symlink() {
    let tmp = TempDir::new("encryption-off-dangling-key");
    let key = tmp.join("db.key");
    let target = tmp.join("nowhere");
    std::os::unix::fs::symlink(&target, &key).unwrap();
    let options = DbOptions::new(ProductName::new("alpha").unwrap()).with_encryption(DbEncryption::Off);
    let error = match Db::open(&tmp.join("state.db"), &schema(), OpenMode::Write, &options) {
        Ok(_) => panic!("Off accepted a dangling key symlink"),
        Err(error) => error,
    };
    assert!(matches!(error, DbError::EncryptionOff { .. }));
    assert!(error.to_string().contains("Off"));
    assert!(std::fs::symlink_metadata(&key).unwrap().file_type().is_symlink());
    assert_eq!(std::fs::read_link(&key).unwrap(), target);
    assert!(!target.exists());
    assert!(std::fs::read_dir(&tmp.path).unwrap().all(|e| !e.unwrap().file_type().unwrap().is_dir()));
}
