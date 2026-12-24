use super::{install_changed_line, ToolId};

#[test]
fn install_changed_line_formats_reason_for_each_tool() {
    let cases = [
        (
            ToolId {
                name: "example",
                label: "Example",
                env_prefix: "EXAMPLE",
            },
            "Install replaced (this daemon is v1.2.3)",
            "[Example daemon] Install replaced (this daemon is v1.2.3); exiting so the next session starts a server from the current install.",
        ),
        (
            ToolId {
                name: "ccting",
                label: "Ccting",
                env_prefix: "CCTING",
            },
            "Install removed (/opt/tool is gone)",
            "[Ccting daemon] Install removed (/opt/tool is gone); exiting so the next session starts a server from the current install.",
        ),
    ];

    for (tool, reason, expected) in cases {
        assert_eq!(install_changed_line(&tool, reason), expected, "{}: {reason}", tool.label);
    }
}
