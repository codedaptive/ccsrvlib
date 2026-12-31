use crate::{DbError, ProductName};

#[test]
fn a_product_name_is_lowercase_letters_digits_and_hyphens() {
    let cases = [
        ("ting", true),
        ("ccsrv-db", true),
        ("a1", true),
        ("", false),
        ("Ting", false),
        ("a b", false),
        ("a/b", false),
        ("..", false),
        ("a_b", false),
        ("é", false),
    ];
    for (name, accepted) in cases {
        match ProductName::new(name) {
            Ok(product) => assert!(accepted && product.0 == name, "{name:?} gave {product:?}"),
            Err(DbError::KeyBackup(why)) => assert!(!accepted && why.contains(&format!("\"{name}\"")), "{name:?}: {why}"),
            Err(other) => panic!("{name:?}: {other:?}"),
        }
    }
}
