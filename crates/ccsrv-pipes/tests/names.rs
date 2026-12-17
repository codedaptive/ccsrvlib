use ccsrv_pipes::pipe_name;
use std::path::PathBuf;

#[test]
fn the_pipe_is_named_for_the_identity_without_its_verbatim_prefix() {
    // Expected hashes from `printf '%s' '<id>' | shasum -a 256`, first 16 hex characters.
    // (case, state identity, expected pipe)
    let rows = [
        (
            "plain drive path",
            r"c:\users\me\.local\state\ccting",
            r"\\.\pipe\ccting-server-b0d699b0599781b7",
        ),
        (
            "verbatim drive path",
            r"\\?\c:\users\me\.local\state\ccting",
            r"\\.\pipe\ccting-server-b0d699b0599781b7",
        ),
        (
            "plain share",
            r"\\server\share\state",
            r"\\.\pipe\ccting-server-fcd57641a2200b32",
        ),
        (
            "verbatim share",
            r"\\?\unc\server\share\state",
            r"\\.\pipe\ccting-server-fcd57641a2200b32",
        ),
    ];
    for (case, state_id, expected) in rows {
        assert_eq!(pipe_name("ccting", state_id), PathBuf::from(expected), "{case}");
    }
}

#[cfg(windows)]
#[test]
fn a_bound_pipe_name_cannot_be_shared_by_two_listeners() {
    use ccsrv_pipes::LocalListener;
    let path = pipe_name("test", &std::process::id().to_string());
    let _listener = LocalListener::bind(&path).unwrap();
    assert!(matches!(LocalListener::bind(&path), Err(e) if e.kind() == std::io::ErrorKind::AddrInUse));
}
