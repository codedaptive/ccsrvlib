use super::tool_for_name;
use ccsrv_daemon::ToolId;

#[test]
fn tool_for_name_accepts_only_lowercase_names_starting_with_a_letter() {
    let cases = [
        ("refalpha", Some(ToolId { name: "refalpha", label: "refalpha", env_prefix: "REFALPHA" })),
        ("ref-b2", Some(ToolId { name: "ref-b2", label: "ref-b2", env_prefix: "REF_B2" })),
        ("", None),
        ("2ref", None),
        ("-ref", None),
        ("Ref", None),
        ("reF", None),
        ("ref_b", None),
        ("ref b", None),
        ("ref/b", None),
        ("r\u{e9}f", None),
    ];
    for (name, expected) in cases {
        assert_eq!(tool_for_name(name).ok(), expected, "{name:?}");
    }
}
