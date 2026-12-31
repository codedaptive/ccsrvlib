use super::DbError;
use std::path::PathBuf;

#[test]
fn an_older_store_names_both_versions_without_a_command() {
    let error = DbError::Older { path: PathBuf::from("/data/t.db"), found: 2, ours: 3 };
    assert_eq!(error.to_string(), "schema version 2 is older than declared 3");
}
