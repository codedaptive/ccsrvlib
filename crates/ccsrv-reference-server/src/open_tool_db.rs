use ccsrv_daemon::ToolId;
use ccsrv_db::persistence_kit::{ColumnDeclaration, SchemaDeclaration, TableDeclaration, TypedValue};
use ccsrv_db::{Db, DbError, DbOptions, OpenMode, ProductName};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn open_tool_db(tool: &ToolId, state_dir: &Path, pid: u32) -> Result<(PathBuf, i64), String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?;
    let path = state_dir.join("state.db");
    let starts = record_start(tool, &path, format!("{pid}-{}", now.as_millis())).map_err(|e| e.to_string())?;
    Ok((path, i64::try_from(starts).map_err(|e| e.to_string())?))
}

fn record_start(tool: &ToolId, path: &Path, id: String) -> Result<usize, DbError> {
    let schema = SchemaDeclaration::new(
        format!("{}-reference", tool.name),
        1,
        vec![TableDeclaration::new("starts", vec![ColumnDeclaration::text("id")], vec!["id".into()])],
    );
    let options = DbOptions::new(ProductName::new(tool.name)?);
    let db = Db::open(path, &schema, OpenMode::Write, &options)?;
    let row = BTreeMap::from([("id".to_string(), TypedValue::Text(id))]);
    db.write(|rows| rows.insert("starts", row).map(|_| ()).map_err(Db::kit))?;
    db.read(|rows| rows.count("starts", None).map_err(Db::kit))
}
