use ccsrv_db::persistence_kit::{ColumnDeclaration, InstallKeyBackup, SchemaDeclaration, TableDeclaration};
use ccsrv_db::{Db, DbOptions, OpenMode, ProductName};
use ccsrv_testkit::TempDir;

#[test]
fn product_backup_isolation() {
    let tmp = TempDir::new("product-backup-isolation");
    let home = tmp.join("home");
    std::fs::create_dir(&home).unwrap();
    let schema = SchemaDeclaration::new(
        "backup-test", 1,
        vec![TableDeclaration::new("notes", vec![ColumnDeclaration::text("id")], vec!["id".into()])],
    );
    for (product, byte) in [("alpha", 7u8), ("beta", 8u8)] {
        let folder = tmp.join(product);
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("db.key"), [byte; 32]).unwrap();
        let backup = InstallKeyBackup::Directory(home.join(format!(".{product}-key-backup")));
        let options = DbOptions::new(ProductName::new(product).unwrap()).with_install_key_backup(backup);
        drop(Db::open(&folder.join("state.db"), &schema, OpenMode::Write, &options).unwrap());
    }
    let mut folders: Vec<_> = std::fs::read_dir(&home).unwrap().map(|e| e.unwrap().file_name()).collect();
    folders.sort();
    assert_eq!(folders, [".alpha-key-backup", ".beta-key-backup"]);
    let record = |name: &str| {
        let entries: Vec<_> = std::fs::read_dir(home.join(name)).unwrap().map(|e| e.unwrap().path()).collect();
        assert_eq!(entries.len(), 1);
        std::fs::read(&entries[0]).unwrap()
    };
    assert_ne!(record(".alpha-key-backup"), record(".beta-key-backup"));
}
