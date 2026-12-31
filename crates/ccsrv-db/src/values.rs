//! Reading typed values out of rows.

use ccstorlib::persistence_kit::{StorageRow, TypedValue};

/// The text in `column` of `row`, or "" when absent or not text.
pub fn text_of(row: &StorageRow, column: &str) -> String {
    match row.get(column) {
        Some(TypedValue::Text(text)) => text.clone(),
        _ => String::new(),
    }
}

/// The integer in `column` of `row`, or 0 when absent or not an integer.
pub fn int_of(row: &StorageRow, column: &str) -> i64 {
    match row.get(column) {
        Some(TypedValue::Int(n)) | Some(TypedValue::Timestamp(n)) | Some(TypedValue::Bitmap(n)) => *n,
        Some(TypedValue::Bool(b)) => i64::from(*b),
        _ => 0,
    }
}
