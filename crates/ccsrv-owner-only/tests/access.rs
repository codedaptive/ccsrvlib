#![cfg(windows)]

use ccsrv_owner_only::{create_owner_only_dir_all, create_owner_only_file};
use ccsrv_testkit::TempDir;

#[test]
fn creating_an_existing_private_file_preserves_its_contents() {
    use std::io::{ErrorKind, Write};
    let tmp = TempDir::new("private");
    let dir = tmp.join("a/b");
    create_owner_only_dir_all(&dir).unwrap();
    let path = dir.join("record");
    create_owner_only_file(&path)
        .unwrap()
        .write_all(b"first")
        .unwrap();
    assert_eq!(
        create_owner_only_file(&path).unwrap_err().kind(),
        ErrorKind::AlreadyExists
    );
    assert_eq!(std::fs::read(&path).unwrap(), b"first");
}

#[cfg(feature = "test-support")]
#[test]
fn missing_folders_are_owner_only_for_their_contents_and_an_existing_one_keeps_its_acl() {
    use ccsrv_owner_only::{current_user_sid, path_owner_and_dacl};
    let tmp = TempDir::new("owner-only-dirs");
    let existing = tmp.join("a");
    std::fs::create_dir(&existing).unwrap();
    let (_, existing_dacl) = path_owner_and_dacl(&existing);
    let sid = current_user_sid().unwrap();
    let leaf = tmp.join("a/b/c");
    create_owner_only_dir_all(&leaf).unwrap();
    // The system may store generic all mapped to FILE_ALL_ACCESS (FA). It may also split an inheritable ACE
    // with generic rights into the mapped one for the folder and an inherit-only (IO) one for its contents.
    // Each form allows only the user, on the folder and everything created under it.
    let expected = [
        format!("D:P(A;OICI;GA;;;{sid})"),
        format!("D:P(A;OICI;FA;;;{sid})"),
        format!("D:P(A;;FA;;;{sid})(A;OICIIO;GA;;;{sid})"),
    ];
    for (case, dir) in [("a/b", tmp.join("a/b")), ("a/b/c", leaf.clone())] {
        let (owned_by_user, dacl) = path_owner_and_dacl(&dir);
        assert!(owned_by_user, "{case}: the owner is not the current user, {sid}");
        assert!(expected.contains(&dacl), "{case}: {dacl}");
    }
    assert_eq!(path_owner_and_dacl(&existing).1, existing_dacl, "a's ACL");
    create_owner_only_dir_all(&leaf).unwrap();
}
