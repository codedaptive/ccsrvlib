use ccsrv_daemon::ToolId;
use ccsrv_db::ProductName;

pub fn tool_for_name(name: &'static str) -> Result<ToolId, String> {
    ProductName::new(name).map_err(|e| e.to_string())?;
    if !name.starts_with(|c: char| c.is_ascii_lowercase()) {
        return Err(format!("the tool name {name:?} is not valid; start it with a lowercase letter"));
    }
    let env_prefix = name.to_ascii_uppercase().replace('-', "_").leak();
    Ok(ToolId { name, label: name, env_prefix })
}
