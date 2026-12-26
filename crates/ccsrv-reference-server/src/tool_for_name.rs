use ccsrv_daemon::ToolId;

pub fn tool_for_name(name: &str) -> Result<ToolId, String> {
    let allowed = name.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'));
    if !allowed || !name.starts_with(|c: char| c.is_ascii_lowercase()) {
        return Err(format!(
            "the tool name {name:?} is not valid; use lowercase letters, digits and '-' only, starting with a letter"
        ));
    }
    let env_prefix = name.to_ascii_uppercase().replace('-', "_").leak();
    let name: &'static str = name.to_string().leak();
    Ok(ToolId { name, label: name, env_prefix })
}
