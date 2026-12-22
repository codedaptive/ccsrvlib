# Changelog

## 1.1.1

- ccsrv-db: a `ReadOnly` open runs no DDL and writes no ledger row, no WAL or sync pragma and no key, so it leaves the database file as it found it. Two exceptions come from SQLite itself: a hot rollback journal left by a crashed writer is rolled back by the first read, and an empty `-wal` and a `-shm` may appear beside a WAL database. A declared table missing from the file reads as empty (no rows, a count of 0, no error) instead of being created. Under `ReadOnly`, `Db::write` and `Db::vacuum` now fail, and a present declared table whose columns lack a declared column or its type is refused at open. `Write` is unchanged and still creates a missing declared table.

## 1.1.0

- ccsrv-db: `Db::vacuum()` gives the space of deleted rows back to the disk (WAL checkpoint TRUNCATE, VACUUM, checkpoint TRUNCATE).
