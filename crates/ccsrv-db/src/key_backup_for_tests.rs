use crate::key_backup_for::key_backup_for;
use crate::{DbEncryption, DbOptions, ProductName};
use ccstorlib::persistence_kit::InstallKeyBackup;
use std::ffi::OsString;

#[test]
fn key_backup_for_picks_the_override_then_the_product() {
    let chosen = InstallKeyBackup::Directory("/chosen".into());
    #[cfg(not(windows))]
    let product_default = InstallKeyBackup::Directory("/h/.alpha-key-backup".into());
    #[cfg(windows)]
    let product_default =
        InstallKeyBackup::Registry { subkey: r"Software\Codedaptive\alpha\InstallKeyBackup".into() };
    let unread: fn() -> Option<OsString> = || panic!("HOME was read");
    let home: fn() -> Option<OsString> = || Some("/h".into());
    let named = DbOptions::new(ProductName::new("alpha").unwrap());
    let overridden = named.clone().with_install_key_backup(chosen.clone());
    let cases = [
        ("off", named.clone().with_encryption(DbEncryption::Off), unread, None),
        ("off with override", overridden.clone().with_encryption(DbEncryption::Off), unread, None),
        ("override", overridden, unread, Some(chosen)),
        ("product", named.clone(), home, Some(product_default)),
    ];
    for (name, options, home, expected) in cases {
        assert_eq!(key_backup_for(&options, home), Ok(expected), "{name}");
    }
    #[cfg(not(windows))]
    {
        let without_home = key_backup_for(&named, || None);
        assert!(
            matches!(&without_home, Err(crate::DbError::KeyBackup(why)) if why.starts_with("HOME is not set")),
            "product without HOME: {without_home:?}"
        );
    }
}
