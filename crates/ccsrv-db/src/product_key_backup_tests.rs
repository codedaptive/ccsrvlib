use crate::{product_key_backup, ProductName};
use ccstorlib::persistence_kit::InstallKeyBackup;

#[test]
fn product_key_backup_names_the_product_or_refuses_home() {
    #[cfg(not(windows))]
    let located = [
        ("alpha", Some("/h"), InstallKeyBackup::Directory("/h/.alpha-key-backup".into())),
        ("ccsrv-db", Some("/h/u"), InstallKeyBackup::Directory("/h/u/.ccsrv-db-key-backup".into())),
    ];
    #[cfg(windows)]
    let located = [(
        "alpha",
        None::<&str>,
        InstallKeyBackup::Registry { subkey: r"Software\Codedaptive\alpha\InstallKeyBackup".into() },
    )];
    for (product, home, expected) in located {
        let name = ProductName::new(product).unwrap();
        assert_eq!(product_key_backup(&name, home.map(Into::into)), Ok(expected), "{product:?} {home:?}");
    }

    #[cfg(not(windows))]
    for (home, token) in [
        (None, "HOME is not set"),
        (Some(""), "HOME is not set"),
        (Some("rel/h"), r#""rel/h""#),
        (Some("r\u{1b}\u{202e}h"), r#""r\u{1b}\u{202e}h""#),
    ] {
        let answer = product_key_backup(&ProductName::new("alpha").unwrap(), home.map(Into::into));
        let kit_detail = |why: &str| why.starts_with("HOME is ") && why.contains(token);
        assert!(matches!(&answer, Err(crate::DbError::KeyBackup(why)) if kit_detail(why)), "{home:?}: {answer:?}");
    }
}
