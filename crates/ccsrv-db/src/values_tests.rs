use crate::{int_of, text_of};
use ccstorlib::persistence_kit::{StorageRow, TypedValue};

#[test]
fn row_text_reads() {
    let cases = [
        ("text", StorageRow::from_pairs(vec![("name", TypedValue::Text("hello".into()))]), "name", "hello"),
        ("missing", StorageRow::from_pairs(vec![("name", TypedValue::Text("hello".into()))]), "missing", ""),
        ("integer", StorageRow::from_pairs(vec![("count", TypedValue::Int(7))]), "count", ""),
    ];
    for (name, row, column, expected) in cases {
        assert_eq!(text_of(&row, column), expected, "{name}");
    }
}

#[test]
fn row_integer_reads() {
    let cases = [
        ("int", StorageRow::from_pairs(vec![("value", TypedValue::Int(42))]), "value", 42),
        ("timestamp", StorageRow::from_pairs(vec![("value", TypedValue::Timestamp(1700000000))]), "value", 1700000000),
        ("bitmap", StorageRow::from_pairs(vec![("value", TypedValue::Bitmap(10))]), "value", 10),
        ("true", StorageRow::from_pairs(vec![("value", TypedValue::Bool(true))]), "value", 1),
        ("false", StorageRow::from_pairs(vec![("value", TypedValue::Bool(false))]), "value", 0),
        ("missing", StorageRow::from_pairs(vec![("value", TypedValue::Int(42))]), "missing", 0),
        ("text", StorageRow::from_pairs(vec![("value", TypedValue::Text("42".into()))]), "value", 0),
    ];
    for (name, row, column, expected) in cases {
        assert_eq!(int_of(&row, column), expected, "{name}");
    }
}
