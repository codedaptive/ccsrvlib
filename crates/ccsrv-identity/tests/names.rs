use ccsrv_identity::ToolId;

#[test]
fn wire_names_and_environment_keys_follow_the_callers_tool() {
    let tool = ToolId {
        name: "myTool",
        label: "Example",
        env_prefix: "CUSTOM",
    };
    assert_eq!(tool.client_key(), "myTool_client");
    assert_eq!(tool.header("Server-Pid"), "MyTool-Server-Pid");
    assert_eq!(tool.env("STATE_DIR"), "CUSTOM_STATE_DIR");
    assert_eq!(tool.log_prefix(), "[Example daemon]");
}
