use ccstorlib::persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

pub(crate) struct MissingTablesRows<'a> {
    pub(crate) inner: Arc<dyn RowStore>,
    pub(crate) missing: &'a [String],
}

impl MissingTablesRows<'_> {
    fn read_or_empty<T: Default>(&self, table: &str, read: impl FnOnce(&dyn RowStore) -> StorageResult<T>) -> StorageResult<T> {
        if self.missing.iter().any(|name| name.eq_ignore_ascii_case(table)) {
            return Ok(T::default());
        }
        read(self.inner.as_ref())
    }
}

impl RowStore for MissingTablesRows<'_> {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.inner.insert(table, values)
    }

    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.inner.upsert(table, values, conflict_columns)
    }

    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        self.inner.update(table, values, predicate)
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.delete(table, predicate)
    }

    fn insert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.inner.insert_sync(table, values)
    }

    fn upsert_sync(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.inner.upsert_sync(table, values, conflict_columns)
    }

    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.delete_sync(table, predicate)
    }

    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.read_or_empty(table, |rows| rows.query(table, predicate, order, limit, offset))
    }

    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.read_or_empty(table, |rows| rows.query_projected(table, columns, predicate, order, limit, offset))
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.read_or_empty(table, |rows| rows.count(table, predicate))
    }

    fn query_projected_skip_corrupt(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.read_or_empty(table, |rows| {
            rows.query_projected_skip_corrupt(table, columns, predicate, order, limit, offset)
        })
    }

    fn query_skip_corrupt(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.read_or_empty(table, |rows| rows.query_skip_corrupt(table, predicate, order, limit, offset))
    }
}
