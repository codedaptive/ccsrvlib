use ccsrv_db::persistence_kit::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use ccsrv_db::{product_key_backup, Db, DbOptions, OpenMode, ProductName};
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
        let product = ProductName::new(product).unwrap();
        let backup = product_key_backup(&product, Some(home.clone().into_os_string())).unwrap();
        let options = DbOptions::new(product).with_install_key_backup(backup);
        drop(Db::open(&folder.join("state.db"), &schema, OpenMode::Write, &options).unwrap());
    }
    let record = |name: &str| {
        let entries: Vec<_> = std::fs::read_dir(home.join(name)).unwrap().map(|e| e.unwrap().path()).collect();
        assert_eq!(entries.len(), 1);
        std::fs::read(&entries[0]).unwrap()
    };
    assert_ne!(record(".alpha-key-backup"), record(".beta-key-backup"));
    assert!(!home.join(".mootx01-key-backup").exists());
}
